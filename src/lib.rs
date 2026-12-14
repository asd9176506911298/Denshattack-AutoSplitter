use asr::{
    future::{next_tick, retry},
    game_engine::unreal::{Module, UnrealPointer, Version},
    signature::Signature,
    timer, Address, Process,
};

asr::async_main!(stable);

const EXE: &str = "Denshattack_Proto-Win64-Shipping.exe";

// https://github.com/LiterallyMetaphorical/LiveSplit-ASL-Developer-Resources/blob/main/Unreal%20Engine%204%2B5%20Signatures
// UE5.6 (From Van Wheel Gone by Nikoheartttv)
// Function that resets GSync (UE 5.6); offset 21 is the RIP displacement pointing to GSync
const GSYNC_SIG: Signature<26> = Signature::new(
    "33 C0 0F 57 C0 F2 0F 11 05 ?? ?? ?? ?? 89 05 ?? ?? ?? ?? 89 05 ?? ?? ?? ?? C3",
);

async fn main() {
    loop {
        let process = Process::wait_attach(EXE).await;
        process
            .until_closes(async {
                let range = retry(|| process.get_module_range(EXE)).await;
                let base = range.0;

                asr::print_message("scanning");
                let module = Module::wait_attach(&process, Version::V5_4, base).await;

                // Resolve the RIP-relative address
                let hit: Address = retry(|| GSYNC_SIG.scan_process_range(&process, range)).await;
                let disp_addr: Address = hit + 21_i32;
                let disp = retry(|| process.read::<i32>(disp_addr)).await;
                let gsync_addr: Address = disp_addr + 0x4_i32 + disp;
                asr::print_limited::<64>(&format_args!(
                    "GSync offset = 0x{:X}",
                    gsync_addr.value() - base.value()
                ));

                // GameInstance -> LocalPlayers[0] -> PlayerController -> TrainCharacter -> ReachedEnd
                let reached_end = UnrealPointer::<6>::new(
                    module.g_engine(),
                    &["0x1248", "0x38", "0x0", "0x30", "0x2f8", "0x2820"],
                );

                let mut was_main_level = false;
                let mut old_end: Option<bool> = None;

                loop {
                    let world = module.get_g_world_uobject(&process);

                    // Start: leaving MainLevel
                    if let Some(name) = world
                        .and_then(|w| w.get_fname::<128>(&process, &module).ok())
                        .filter(|n| !n.matches("None"))
                    {
                        let is_main = name.matches("MainLevel");
                        if was_main_level && !is_main {
                            timer::start();
                        }
                        was_main_level = is_main;
                    }

                    // Load removal
                    let gsync = process.read::<i32>(gsync_addr).unwrap_or(0) != 0;
                    if gsync || world.is_none() {
                        timer::pause_game_time();
                    } else {
                        timer::resume_game_time();
                    }

                    // Split: ReachedEnd changes from false to true
                    let end = reached_end
                        .deref::<u8>(&process, &module)
                        .map_or(false, |v| v != 0);
                    if old_end == Some(false) && end {
                        timer::split();
                    }
                    old_end = Some(end);

                    next_tick().await;
                }
            })
            .await;
    }
}