use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use regex_lite::Regex;

pub struct TargetInfo {
    os: OsString,
    env: OsString,
    abi: OsString,
}

impl TargetInfo {
    /// Get target information from environment variables set for Cargo build scripts.
    ///
    /// The values are read from `CARGO_CFG_TARGET_*` environment variables. Panics if any are
    /// unset.
    pub fn from_build_script_env() -> TargetInfo {
        use std::env::var_os;

        TargetInfo {
            os: var_os("CARGO_CFG_TARGET_OS").expect("CARGO_CFG_TARGET_OS not set"),
            env: var_os("CARGO_CFG_TARGET_ENV").expect("CARGO_CFG_TARGET_ENV not set"),
            abi: var_os("CARGO_CFG_TARGET_ABI").expect("CARGO_CFG_TARGET_ABI not set"),
        }
    }
}

pub enum VersionPolicy {
    /// Only an exactly major and minor version match is accepted.
    Exact,
    /// A larger major version or equal major version with minor version
    /// equal or greater is accepted.
    NotOlder,
}

pub struct LlvmConfig {
    path: PathBuf,
    version: semver::Version,
}

impl LlvmConfig {
    fn binary_names(options: &SearchOptions, f: impl FnMut(&str) -> bool) -> Option<String> {
        let (major, minor) = options.target_version;
        let candidates = [
            format_args!("llvm-config-{}", major),
            format_args!("llvm-config{}", major),
            format_args!("llvm{}-config", major),
            format_args!("llvm-config-{}.{}", major, minor),
            format_args!("llvm-config{}{}", major, minor),
            format_args!("llvm-config"),
        ];

        // TODO: also search for {}.exe on windows targets?
        // If we're just trying to execute it might not be needed.
        for candidate in candidates {}
    }

    fn parse_version(version: &str) {

        let m = Regex::new(r"^(?P<major>\d+)\.(?P<minor>\d+)(?:\.(?P<patch>\d+))??")
            .unwrap().captures(&stdout);
        if let Some(c) = m {
            c["major"].parse::<u32>();
            c["minor"].parse::<u32>();
    }

    fn from_binary_path(path: &Path) -> Result<Self, std::io::Error> {
        use std::process::{Command, Output};

        let mut cmd = Command::new(path);
        cmd.arg("--version");
        let Output { status, stdout, stderr} = cmd.output()?;
        if status.success() {
            let stdout = String::from_utf8_lossy(&stdout);
            } else {
                Err(std::io::Error::new(std::io::ErrorKind::Other,
                format!("{path:?} returned unparseable version string: {stdout:?}")))
            }
        } else {
            let stdout = String::from_utf8_lossy(&stdout);
            let stderr = String::from_utf8_lossy(&stderr);
            Err(std::io::Error::new(std::io::ErrorKind::Other,
            format!(
                "{path:?} --version returned failure code {status}: \
                   stdout={stdout}, stderr={stderr}"
            )))
        }

    }

    fn is_compatible(bin_path: &Path, options: &SearchOptions) -> bool {
    }

    pub fn in_prefix(mut prefix: PathBuf, options: SearchOptions) -> Option<Self> {
        prefix.push("bin");
        Self::binary_names(&options, |path| {
            prefix.push(path);
            let mut cmd = Command::new(prefix)
            todo!("execute path");
            prefix.pop();
        });
    }

    pub fn on_path(options: SearchOptions) -> Option<Self> {
        todo!()
    }
}

struct SearchOptions {
    /// The desired LLVM version to search for (major, minor).
    ///
    /// Version 23.1 would be `(23, 1)`.
    pub target_version: (u32, u32),

    /// How strictly to consider `target_version`.
    ///
    /// Defaults to any version at least as new as the target.
    pub version_policy: VersionPolicy,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            target_version: (0, 0),
            version_policy: VersionPolicy::NotOlder,
        }
    }
}

pub struct BuildOptions {
    /// If true (the default), strip known-problematic options from `llvm-config --cflags`.
    ///
    /// `llvm-config` includes the options used to build itself in the flags required
    /// to build against LLVM, which can sometimes include options that were understood
    /// by the compiler that built LLVM but
    pub clean_cflags: bool,

    /// If true and targeting a MSVC environment, force linking against the debug MSVC runtime
    /// (msvcrtd).
    ///
    /// If false, the runtime library will be selected to match the LLVM
    /// build type (Release vs Debug).
    pub force_debug_msvcrt: bool,

    pub force_link_libffi: bool,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            clean_cflags: true,
            force_debug_msvcrt: false,
            force_link_libffi: false,
        }
    }
}

