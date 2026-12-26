// Prevents an additional console window on Windows in release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
fn apply_linux_stability_fixes() {
    // Raise soft RLIMIT_NOFILE toward hard limit (capped at 65536) so desktop
    // D-Bus/pidfd leaks (e.g. Ubuntu 26.04) cannot exhaust the 1024 default and
    // crash WebKitGTK shared memory allocation.
    unsafe {
        let mut rl = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut rl) == 0 {
            let target = rl.rlim_max.min(65536);
            if rl.rlim_cur < target {
                rl.rlim_cur = target;
                let _ = libc::setrlimit(libc::RLIMIT_NOFILE, &rl);
            }
        }
    }

    // Avoid WebKitGTK DMA-BUF / Mesa libgallium aborts on Wayland + AMD GPUs
    // unless the user explicitly overrides the variable.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    apply_linux_stability_fixes();
    kairn_lib::run()
}
