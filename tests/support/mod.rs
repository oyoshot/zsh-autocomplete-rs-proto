use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Forward `LLVM_PROFILE_FILE` to child processes whose environment was cleared
/// so coverage runs write `.profraw` files into the runner's profile directory
/// instead of the subprocess working directory.
pub fn preserve_coverage_env(command: &mut Command) -> &mut Command {
    if let Some(profile) = env::var_os("LLVM_PROFILE_FILE") {
        command.env("LLVM_PROFILE_FILE", profile);
    }
    command
}

/// Stage the public shell files outside the checkout, as a package would.
#[allow(dead_code)]
pub fn install_zsh_plugin(root: &Path, compiled: bool) -> PathBuf {
    let directory = root.join("share/zsh-autocomplete-rs");
    fs::create_dir_all(&directory).unwrap();
    for name in [
        "zsh-autocomplete-rs.plugin.zsh",
        "_zacrs_util.zsh",
        "_zacrs_gather.zsh",
        "_zacrs_compsys.zsh",
        "_zacrs_protocol.zsh",
    ] {
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("shell")
                .join(name),
            directory.join(name),
        )
        .unwrap();
    }
    if compiled {
        let output = Command::new("zsh")
            .args([
                "-dfc",
                "for file in \"$1\"/*.zsh; do zcompile -U \"$file\" || exit; done",
                "_",
            ])
            .arg(&directory)
            .env_clear()
            .env("PATH", env::var_os("PATH").unwrap_or_default())
            .env("HOME", root)
            .env("ZDOTDIR", root)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    directory.join("zsh-autocomplete-rs.plugin.zsh")
}
