use std::path::Path;

#[cfg(windows)]
mod windows {
    use super::Path;
    use std::env;
    use winreg::{
        enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_BINARY},
        RegKey, RegValue,
    };

    const APP_NAME: &str = "weischeduler";
    const RUN_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run";
    const STARTUP_APPROVED_KEY: &str =
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
    const STARTUP_APPROVED_ENABLED: [u8; 12] = [
        0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];

    pub fn enable() -> Result<(), String> {
        let executable = env::current_exe().map_err(|error| format!("获取程序路径失败: {error}"))?;
        let command = format!(r#""{}""#, executable.display());
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        hkcu.open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE)
            .map_err(|error| format!("打开 Windows 启动项失败: {error}"))?
            .set_value(APP_NAME, &command)
            .map_err(|error| format!("写入 Windows 启动项失败: {error}"))?;

        if let Ok(startup_approved) =
            hkcu.open_subkey_with_flags(STARTUP_APPROVED_KEY, KEY_SET_VALUE)
        {
            startup_approved
                .set_raw_value(
                    APP_NAME,
                    &RegValue {
                        vtype: REG_BINARY,
                        bytes: STARTUP_APPROVED_ENABLED.to_vec(),
                    },
                )
                .map_err(|error| format!("启用 Windows 启动项失败: {error}"))?;
        }
        Ok(())
    }

    pub fn disable() -> Result<(), String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let run = hkcu
            .open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE)
            .map_err(|error| format!("打开 Windows 启动项失败: {error}"))?;
        match run.delete_value(APP_NAME) {
            Ok(()) => Ok(()),
            Err(error) if error.raw_os_error() == Some(2) => Ok(()),
            Err(error) => Err(format!("关闭 Windows 启动项失败: {error}")),
        }
    }

    pub fn is_enabled() -> Result<bool, String> {
        let executable = env::current_exe().map_err(|error| format!("获取程序路径失败: {error}"))?;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let run = hkcu
            .open_subkey_with_flags(RUN_KEY, KEY_READ)
            .map_err(|error| format!("打开 Windows 启动项失败: {error}"))?;
        let configured = match run.get_value::<String, _>(APP_NAME) {
            Ok(value) => value,
            Err(_) => return Ok(false),
        };

        let configured_path = configured
            .trim()
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .unwrap_or(configured.trim());
        Ok(Path::new(configured_path)
            .to_string_lossy()
            .eq_ignore_ascii_case(&executable.to_string_lossy()))
    }
}

#[cfg(not(windows))]
mod windows {
    pub fn enable() -> Result<(), String> {
        Err("Windows 启动项仅支持 Windows 桌面应用".into())
    }

    pub fn disable() -> Result<(), String> {
        Err("Windows 启动项仅支持 Windows 桌面应用".into())
    }

    pub fn is_enabled() -> Result<bool, String> {
        Err("Windows 启动项仅支持 Windows 桌面应用".into())
    }
}

pub fn enable() -> Result<(), String> {
    windows::enable()
}

pub fn disable() -> Result<(), String> {
    windows::disable()
}

pub fn is_enabled() -> Result<bool, String> {
    windows::is_enabled()
}
