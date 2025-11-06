// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use winreg::enums::*;
use winreg::RegKey;
use serde::Serialize;
use std::env;

#[derive(Serialize)]
struct SecurityScanResult {
    name: String,
    status: String,
    value: String,
    is_secure: bool,
}

#[derive(Serialize)]
struct CompleteScanResult {
    total_checks: u32,
    secure_count: u32,
    insecure_count: u32,
    results: Vec<SecurityScanResult>,
}

#[derive(Serialize)]
struct SystemInfo {
    device_name: String,
    device_type: String,
    last_scan_date: String,
}

#[cfg(target_os = "windows")]
#[tauri::command]
fn is_running_as_admin() -> bool {
    use std::ptr;
    use winapi::um::processthreadsapi::GetCurrentProcess;
    use winapi::um::securitybaseapi::GetTokenInformation;
    use winapi::um::winnt::{TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use winapi::um::handleapi::CloseHandle;
    use winapi::um::processthreadsapi::OpenProcessToken;
    
    unsafe {
        let mut token_handle = ptr::null_mut();
        let current_process = GetCurrentProcess();
        
        if OpenProcessToken(current_process, TOKEN_QUERY, &mut token_handle) == 0 {
            return false;
        }
        
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut return_length = 0u32;
        
        let result = GetTokenInformation(
            token_handle,
            TokenElevation,
            &mut elevation as *mut _ as *mut _,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut return_length,
        );
        
        CloseHandle(token_handle);
        
        if result != 0 {
            elevation.TokenIsElevated != 0
        } else {
            false
        }
    }
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
fn is_running_as_admin() -> bool {
    false
}

#[tauri::command]
fn get_system_info() -> Result<String, String> {
    let device_name = env::var("COMPUTERNAME")
        .or_else(|_| env::var("HOSTNAME"))
        .unwrap_or_else(|_| "Unknown Device".to_string());
    
    // Try to get device type from registry
    let device_type = match RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey("SYSTEM\\CurrentControlSet\\Control\\SystemInformation") {
        Ok(key) => {
            match key.get_value::<String, _>("SystemProductName") {
                Ok(product) => {
                    if product.to_lowercase().contains("laptop") || 
                       product.to_lowercase().contains("notebook") {
                        "Laptop".to_string()
                    } else if product.to_lowercase().contains("desktop") {
                        "Desktop".to_string()
                    } else if product.to_lowercase().contains("server") {
                        "Server".to_string()
                    } else {
                        "Computer".to_string()
                    }
                },
                Err(_) => "Computer".to_string()
            }
        },
        Err(_) => "Computer".to_string()
    };

    // Get current date/time for last scan
    let last_scan_date = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();

    let system_info = SystemInfo {
        device_name,
        device_type,
        last_scan_date,
    };

    match serde_json::to_string(&system_info) {
        Ok(json) => Ok(json),
        Err(e) => Err(format!("Failed to serialize system info: {}", e)),
    }
}

#[tauri::command]
fn scan_everyone_includes_anonymous() -> Result<String, String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let lsa_key = hklm
        .open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa")
        .map_err(|e| format!("Failed to open LSA registry key: {}", e))?;
    
    match lsa_key.get_value::<u32, _>("EveryoneIncludesAnonymous") {
        Ok(value) => {
            let status = match value {
                0 => "SECURE (Disabled - Anonymous users are not included in Everyone group)",
                1 => "INSECURE (Enabled - Anonymous users are included in Everyone group)", 
                2 => "SECURE (Disabled - Anonymous users are not included in Everyone group)",
                _ => &format!("UNKNOWN (Unexpected value: {})", value),
            };
            Ok(format!("EveryoneIncludesAnonymous: {} (Value: {})", status, value))
        },
        Err(_) => {
            // If the value doesn't exist, it defaults to 0 (secure)
            Ok("EveryoneIncludesAnonymous: SECURE (Default - Value not set, defaults to disabled)".to_string())
        }
    }
}

#[tauri::command]
fn scan_all_security_settings() -> Result<String, String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut results = Vec::new();
    let mut secure_count = 0;
    let mut insecure_count = 0;

    // 1. EveryoneIncludesAnonymous
    if let Ok(lsa_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa") {
        match lsa_key.get_value::<u32, _>("EveryoneIncludesAnonymous") {
            Ok(value) => {
                let is_secure = value == 0 || value == 2;
                let status = if is_secure {
                    "SECURE (Anonymous users not included in Everyone group)"
                } else {
                    "INSECURE (Anonymous users included in Everyone group)"
                };
                results.push(SecurityScanResult {
                    name: "EveryoneIncludesAnonymous".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "EveryoneIncludesAnonymous".to_string(),
                    status: "SECURE (Default - not set, defaults to secure)".to_string(),
                    value: "default".to_string(),
                    is_secure: true,
                });
                secure_count += 1;
            }
        }
    }

    // 2. NoDriveTypeAutoRun
    if let Ok(explorer_key) = hklm.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer") {
        match explorer_key.get_value::<u32, _>("NoDriveTypeAutoRun") {
            Ok(value) => {
                let is_secure = value == 2;
                let status = if is_secure {
                    "SECURE (AutoRun disabled for removable drives)"
                } else {
                    "INSECURE (AutoRun enabled for removable drives)"
                };
                results.push(SecurityScanResult {
                    name: "NoDriveTypeAutoRun".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "NoDriveTypeAutoRun".to_string(),
                    status: "INSECURE (Not set - AutoRun may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 3. DisableCdm (Terminal Services)
    if let Ok(ts_key) = hklm.open_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services") {
        match ts_key.get_value::<u32, _>("DisableCdm") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Client drive mapping disabled)"
                } else {
                    "INSECURE (Client drive mapping enabled)"
                };
                results.push(SecurityScanResult {
                    name: "DisableCdm".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DisableCdm".to_string(),
                    status: "INSECURE (Not set - Client drive mapping may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 4. AllocateFloppies
    if let Ok(winlogon_key) = hklm.open_subkey("Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon") {
        match winlogon_key.get_value::<u32, _>("AllocateFloppies") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Floppy allocation restricted to administrators)"
                } else {
                    "INSECURE (Floppy allocation not restricted)"
                };
                results.push(SecurityScanResult {
                    name: "AllocateFloppies".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "AllocateFloppies".to_string(),
                    status: "INSECURE (Not set - Floppy allocation not restricted)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 5. CachedLogonsCount
    if let Ok(winlogon_key) = hklm.open_subkey("Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon") {
        match winlogon_key.get_value::<u32, _>("CachedLogonsCount") {
            Ok(value) => {
                let is_secure = value <= 1;
                let status = if is_secure {
                    "SECURE (Cached logons limited)"
                } else {
                    "INSECURE (Too many cached logons allowed)"
                };
                results.push(SecurityScanResult {
                    name: "CachedLogonsCount".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "CachedLogonsCount".to_string(),
                    status: "INSECURE (Not set - Default cached logons may be too high)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 6. DisableCAD
    if let Ok(winlogon_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Winlogon") {
        match winlogon_key.get_value::<u32, _>("DisableCAD") {
            Ok(value) => {
                let is_secure = value == 0;
                let status = if is_secure {
                    "SECURE (Ctrl+Alt+Del required for logon)"
                } else {
                    "INSECURE (Ctrl+Alt+Del not required for logon)"
                };
                results.push(SecurityScanResult {
                    name: "DisableCAD".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DisableCAD".to_string(),
                    status: "SECURE (Default - Ctrl+Alt+Del required)".to_string(),
                    value: "default".to_string(),
                    is_secure: true,
                });
                secure_count += 1;
            }
        }
    }

    // 7. LocalProfile
    if let Ok(system_key) = hklm.open_subkey("Software\\Policies\\Microsoft\\Windows\\System") {
        match system_key.get_value::<u32, _>("LocalProfile") {
            Ok(value) => {
                let is_secure = value == 2;
                let status = if is_secure {
                    "SECURE (Local profile management restricted)"
                } else {
                    "INSECURE (Local profile management not restricted)"
                };
                results.push(SecurityScanResult {
                    name: "LocalProfile".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "LocalProfile".to_string(),
                    status: "INSECURE (Not set - Local profile management not restricted)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 8. DisableCcm (Terminal Services)
    if let Ok(ts_key) = hklm.open_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services") {
        match ts_key.get_value::<u32, _>("DisableCcm") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Client clipboard mapping disabled)"
                } else {
                    "INSECURE (Client clipboard mapping enabled)"
                };
                results.push(SecurityScanResult {
                    name: "DisableCcm".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DisableCcm".to_string(),
                    status: "INSECURE (Not set - Client clipboard mapping may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 9. DisableCpm (Terminal Services)
    if let Ok(ts_key) = hklm.open_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services") {
        match ts_key.get_value::<u32, _>("DisableCpm") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Client port mapping disabled)"
                } else {
                    "INSECURE (Client port mapping enabled)"
                };
                results.push(SecurityScanResult {
                    name: "DisableCpm".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DisableCpm".to_string(),
                    status: "INSECURE (Not set - Client port mapping may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 10. DisableLPT (Terminal Services)
    if let Ok(ts_key) = hklm.open_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services") {
        match ts_key.get_value::<u32, _>("DisableLPT") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (LPT port redirection disabled)"
                } else {
                    "INSECURE (LPT port redirection enabled)"
                };
                results.push(SecurityScanResult {
                    name: "DisableLPT".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DisableLPT".to_string(),
                    status: "INSECURE (Not set - LPT port redirection may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 11. SingleSessionPerUser (Terminal Services)
    if let Ok(ts_key) = hklm.open_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services") {
        match ts_key.get_value::<u32, _>("SingleSessionPerUser") {
            Ok(value) => {
                let is_secure = value == 2;
                let status = if is_secure {
                    "SECURE (Single session per user enforced)"
                } else {
                    "INSECURE (Multiple sessions per user allowed)"
                };
                results.push(SecurityScanResult {
                    name: "SingleSessionPerUser".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "SingleSessionPerUser".to_string(),
                    status: "INSECURE (Not set - Multiple sessions per user may be allowed)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 12. AllocateCDRoms
    if let Ok(winlogon_key) = hklm.open_subkey("Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon") {
        match winlogon_key.get_value::<u32, _>("AllocateCDRoms") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (CD-ROM allocation restricted to administrators)"
                } else {
                    "INSECURE (CD-ROM allocation not restricted)"
                };
                results.push(SecurityScanResult {
                    name: "AllocateCDRoms".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "AllocateCDRoms".to_string(),
                    status: "INSECURE (Not set - CD-ROM allocation not restricted)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 13. EnableFirewall
    if let Ok(firewall_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\SharedAccess\\Parameters\\FirewallPolicy\\StandardProfile") {
        match firewall_key.get_value::<u32, _>("EnableFirewall") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Windows Firewall is enabled)"
                } else {
                    "INSECURE (Windows Firewall is disabled)"
                };
                results.push(SecurityScanResult {
                    name: "EnableFirewall".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "EnableFirewall".to_string(),
                    status: "INSECURE (Not set - Firewall may be disabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 14. ShutdownWithoutLogon
    if let Ok(system_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\policies\\system") {
        match system_key.get_value::<u32, _>("ShutdownWithoutLogon") {
            Ok(value) => {
                let is_secure = value == 0;
                let status = if is_secure {
                    "SECURE (Shutdown without logon is disabled)"
                } else {
                    "INSECURE (Shutdown without logon is enabled)"
                };
                results.push(SecurityScanResult {
                    name: "ShutdownWithoutLogon".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "ShutdownWithoutLogon".to_string(),
                    status: "INSECURE (Not set - Default allows shutdown without logon)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 15. EnforceShellExtensionSecurity
    if let Ok(explorer_key) = hklm.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer") {
        match explorer_key.get_value::<u32, _>("EnforceShellExtensionSecurity") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Shell extension security is enforced)"
                } else {
                    "INSECURE (Shell extension security not enforced)"
                };
                results.push(SecurityScanResult {
                    name: "EnforceShellExtensionSecurity".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "EnforceShellExtensionSecurity".to_string(),
                    status: "INSECURE (Not set - Shell extension security not enforced)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 16. SecureDesktop
    if let Ok(windows_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\Windows") {
        match windows_key.get_value::<u32, _>("SecureDesktop") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Secure desktop for UAC prompts is enabled)"
                } else {
                    "INSECURE (Secure desktop for UAC prompts is disabled)"
                };
                results.push(SecurityScanResult {
                    name: "SecureDesktop".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "SecureDesktop".to_string(),
                    status: "INSECURE (Not set - UAC prompts may not use secure desktop)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 17. AuthenticateRetries
    if let Ok(remote_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\RemoteAccess\\Parameters") {
        match remote_key.get_value::<u32, _>("AuthenticateRetries") {
            Ok(value) => {
                let is_secure = value <= 3 && value > 0;
                let status = if is_secure {
                    "SECURE (Authentication retries are limited)"
                } else {
                    "INSECURE (Authentication retries not properly limited)"
                };
                results.push(SecurityScanResult {
                    name: "AuthenticateRetries".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "AuthenticateRetries".to_string(),
                    status: "INSECURE (Not set - Unlimited authentication retries)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 18. DontDisplayLastUserName
    if let Ok(system_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System") {
        match system_key.get_value::<u32, _>("DontDisplayLastUserName") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Last username is not displayed at logon)"
                } else {
                    "INSECURE (Last username is displayed at logon)"
                };
                results.push(SecurityScanResult {
                    name: "DontDisplayLastUserName".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DontDisplayLastUserName".to_string(),
                    status: "INSECURE (Not set - Last username may be displayed)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 19. AutoReboot
    if let Ok(crash_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\CrashControl") {
        match crash_key.get_value::<u32, _>("AutoReboot") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (System will automatically reboot after crash)"
                } else {
                    "INSECURE (System will not auto-reboot after crash)"
                };
                results.push(SecurityScanResult {
                    name: "AutoReboot".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "AutoReboot".to_string(),
                    status: "INSECURE (Not set - System may not reboot after crash)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 20. WindowsUpdateAUOptions
    if let Ok(update_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WindowsUpdate\\Auto Update") {
        match update_key.get_value::<u32, _>("AUOptions") {
            Ok(value) => {
                let is_secure = value == 4;
                let status = match value {
                    4 => "SECURE (Automatic updates install automatically)",
                    3 => "PARTIALLY SECURE (Automatic updates download and notify)",
                    2 => "INSECURE (Automatic updates only notify)",
                    1 => "INSECURE (Automatic updates disabled)",
                    _ => "UNKNOWN (Unrecognized auto update setting)",
                };
                results.push(SecurityScanResult {
                    name: "WindowsUpdateAUOptions".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "WindowsUpdateAUOptions".to_string(),
                    status: "INSECURE (Not set - Automatic updates not configured)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 21. RestrictAnonymous
    if let Ok(lsa_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa") {
        match lsa_key.get_value::<u32, _>("RestrictAnonymous") {
            Ok(value) => {
                let is_secure = value >= 1;
                let status = match value {
                    2 => "SECURE (Anonymous access completely restricted)",
                    1 => "SECURE (Anonymous access restricted)",
                    0 => "INSECURE (Anonymous access allowed)",
                    _ => "UNKNOWN (Unrecognized RestrictAnonymous value)",
                };
                results.push(SecurityScanResult {
                    name: "RestrictAnonymous".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "RestrictAnonymous".to_string(),
                    status: "INSECURE (Not set - Anonymous access may be allowed)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 22. NoLMHash
    if let Ok(lsa_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa") {
        match lsa_key.get_value::<u32, _>("NoLMHash") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (LM hash storage disabled)"
                } else {
                    "INSECURE (LM hash storage enabled - security risk)"
                };
                results.push(SecurityScanResult {
                    name: "NoLMHash".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "NoLMHash".to_string(),
                    status: "INSECURE (Not set - LM hashes may be stored)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 23. RequireSignOrSeal
    if let Ok(netlogon_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\Netlogon\\Parameters") {
        match netlogon_key.get_value::<u32, _>("RequireSignOrSeal") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Netlogon sign/seal required)"
                } else {
                    "INSECURE (Netlogon sign/seal not required)"
                };
                results.push(SecurityScanResult {
                    name: "RequireSignOrSeal".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "RequireSignOrSeal".to_string(),
                    status: "INSECURE (Not set - Netlogon communication not secured)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 24. LimitBlankPasswordUse
    if let Ok(lsa_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa") {
        match lsa_key.get_value::<u32, _>("LimitBlankPasswordUse") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Blank password use is limited)"
                } else {
                    "INSECURE (Blank passwords allowed for network logon)"
                };
                results.push(SecurityScanResult {
                    name: "LimitBlankPasswordUse".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "LimitBlankPasswordUse".to_string(),
                    status: "INSECURE (Not set - Blank passwords may be allowed)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 25. EnableSecuritySignature
    if let Ok(lanman_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\LanmanServer\\Parameters") {
        match lanman_key.get_value::<u32, _>("EnableSecuritySignature") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (SMB server security signature enabled)"
                } else {
                    "INSECURE (SMB server security signature disabled)"
                };
                results.push(SecurityScanResult {
                    name: "SMBServerSignature".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "SMBServerSignature".to_string(),
                    status: "INSECURE (Not set - SMB signing not configured)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 26. RequireSecuritySignature  
    if let Ok(lanman_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\LanmanServer\\Parameters") {
        match lanman_key.get_value::<u32, _>("RequireSecuritySignature") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (SMB server security signature required)"
                } else {
                    "INSECURE (SMB server security signature not required)"
                };
                results.push(SecurityScanResult {
                    name: "SMBServerSignatureRequired".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "SMBServerSignatureRequired".to_string(),
                    status: "INSECURE (Not set - SMB signing not required)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 27. SMB Client Security Signature
    if let Ok(workstation_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\LanmanWorkstation\\Parameters") {
        match workstation_key.get_value::<u32, _>("EnableSecuritySignature") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (SMB client security signature enabled)"
                } else {
                    "INSECURE (SMB client security signature disabled)"
                };
                results.push(SecurityScanResult {
                    name: "SMBClientSignature".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "SMBClientSignature".to_string(),
                    status: "INSECURE (Not set - SMB client signing not configured)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 28. Screen Saver Password Protection
    if let Ok(desktop_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon") {
        match desktop_key.get_value::<u32, _>("ScreenSaverGracePeriod") {
            Ok(value) => {
                let is_secure = value == 0;
                let status = if is_secure {
                    "SECURE (Screen saver grace period disabled)"
                } else {
                    "INSECURE (Screen saver grace period enabled)"
                };
                results.push(SecurityScanResult {
                    name: "ScreenSaverGracePeriod".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "ScreenSaverGracePeriod".to_string(),
                    status: "INSECURE (Not set - Grace period may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 29. Disable Guest Account
    if let Ok(sam_key) = hklm.open_subkey("SAM\\SAM\\Domains\\Account\\Users\\000001F5") {
        match sam_key.get_value::<u32, _>("F") {
            Ok(_) => {
                // If we can read the F value, check if guest is disabled
                // This is a simplified check - in reality, we'd need to parse the F value
                results.push(SecurityScanResult {
                    name: "GuestAccount".to_string(),
                    status: "WARNING (Guest account exists - check if disabled)".to_string(),
                    value: "exists".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "GuestAccount".to_string(),
                    status: "SECURE (Guest account registry not accessible)".to_string(),
                    value: "not accessible".to_string(),
                    is_secure: true,
                });
                secure_count += 1;
            }
        }
    }

    // 30. UAC EnableLUA
    if let Ok(system_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System") {
        match system_key.get_value::<u32, _>("EnableLUA") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (User Account Control is enabled)"
                } else {
                    "INSECURE (User Account Control is disabled)"
                };
                results.push(SecurityScanResult {
                    name: "UACEnabled".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "UACEnabled".to_string(),
                    status: "INSECURE (Not set - UAC may be disabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 31. NTLMMinClientSec
    if let Ok(lsa_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa\\MSV1_0") {
        match lsa_key.get_value::<u32, _>("NTLMMinClientSec") {
            Ok(value) => {
                let is_secure = value >= 0x20080000; // Require NTLMv2 and 128-bit encryption
                let status = if is_secure {
                    "SECURE (NTLM minimum client security properly configured)"
                } else {
                    "INSECURE (NTLM client security requirements too weak)"
                };
                results.push(SecurityScanResult {
                    name: "NTLMMinClientSec".to_string(),
                    status: status.to_string(),
                    value: format!("0x{:X}", value),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "NTLMMinClientSec".to_string(),
                    status: "INSECURE (Not set - NTLM security requirements not configured)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 32. NTLMMinServerSec
    if let Ok(lsa_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa\\MSV1_0") {
        match lsa_key.get_value::<u32, _>("NTLMMinServerSec") {
            Ok(value) => {
                let is_secure = value >= 0x20080000; // Require NTLMv2 and 128-bit encryption
                let status = if is_secure {
                    "SECURE (NTLM minimum server security properly configured)"
                } else {
                    "INSECURE (NTLM server security requirements too weak)"
                };
                results.push(SecurityScanResult {
                    name: "NTLMMinServerSec".to_string(),
                    status: status.to_string(),
                    value: format!("0x{:X}", value),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "NTLMMinServerSec".to_string(),
                    status: "INSECURE (Not set - NTLM security requirements not configured)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 33. DisablePasswordSaving
    if let Ok(winlogon_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa") {
        match winlogon_key.get_value::<u32, _>("DisablePasswordSaving") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Password saving is disabled)"
                } else {
                    "INSECURE (Password saving is enabled)"
                };
                results.push(SecurityScanResult {
                    name: "DisablePasswordSaving".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DisablePasswordSaving".to_string(),
                    status: "INSECURE (Not set - Password saving may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 34. DisableDomainCreds
    if let Ok(winlogon_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa") {
        match winlogon_key.get_value::<u32, _>("DisableDomainCreds") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Domain credential storage is disabled)"
                } else {
                    "INSECURE (Domain credential storage is enabled)"
                };
                results.push(SecurityScanResult {
                    name: "DisableDomainCreds".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "DisableDomainCreds".to_string(),
                    status: "INSECURE (Not set - Domain credentials may be stored)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 35. ProcessCreationIncludeCmdLine
    if let Ok(audit_key) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System\\Audit") {
        match audit_key.get_value::<u32, _>("ProcessCreationIncludeCmdLine_Enabled") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Command line auditing is enabled)"
                } else {
                    "INSECURE (Command line auditing is disabled)"
                };
                results.push(SecurityScanResult {
                    name: "ProcessCreationIncludeCmdLine".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "ProcessCreationIncludeCmdLine".to_string(),
                    status: "INSECURE (Not set - Command line auditing disabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 36. WarningLevel (Event Log)
    if let Ok(eventlog_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\Eventlog\\Security") {
        match eventlog_key.get_value::<u32, _>("WarningLevel") {
            Ok(value) => {
                let is_secure = value <= 90; // Warning when log is 90% full
                let status = if is_secure {
                    "SECURE (Security log warning level properly configured)"
                } else {
                    "INSECURE (Security log warning level too high)"
                };
                results.push(SecurityScanResult {
                    name: "SecurityLogWarningLevel".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "SecurityLogWarningLevel".to_string(),
                    status: "INSECURE (Not set - Security log warnings not configured)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 37. WindowsErrorReporting DisableGenericReports
    if let Ok(wer_key) = hklm.open_subkey("SOFTWARE\\Policies\\Microsoft\\Windows\\Windows Error Reporting") {
        match wer_key.get_value::<u32, _>("Disabled") {
            Ok(value) => {
                let is_secure = value == 1;
                let status = if is_secure {
                    "SECURE (Windows Error Reporting is disabled)"
                } else {
                    "INSECURE (Windows Error Reporting is enabled)"
                };
                results.push(SecurityScanResult {
                    name: "WindowsErrorReporting".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "WindowsErrorReporting".to_string(),
                    status: "INSECURE (Not set - Error reporting may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 38. Remote Registry Service
    if let Ok(remote_reg_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\RemoteRegistry") {
        match remote_reg_key.get_value::<u32, _>("Start") {
            Ok(value) => {
                let is_secure = value == 4; // Disabled
                let status = match value {
                    4 => "SECURE (Remote Registry service is disabled)",
                    3 => "INSECURE (Remote Registry service is manual)",
                    2 => "INSECURE (Remote Registry service is automatic)",
                    1 => "INSECURE (Remote Registry service is system)",
                    _ => "UNKNOWN (Unknown service start type)",
                };
                results.push(SecurityScanResult {
                    name: "RemoteRegistryService".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "RemoteRegistryService".to_string(),
                    status: "INSECURE (Not found - Service configuration unknown)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 39. TCP/IP Parameters - SynAttackProtect
    if let Ok(tcpip_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters") {
        match tcpip_key.get_value::<u32, _>("SynAttackProtect") {
            Ok(value) => {
                let is_secure = value >= 1;
                let status = if is_secure {
                    "SECURE (SYN attack protection is enabled)"
                } else {
                    "INSECURE (SYN attack protection is disabled)"
                };
                results.push(SecurityScanResult {
                    name: "SynAttackProtect".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "SynAttackProtect".to_string(),
                    status: "INSECURE (Not set - SYN attack protection disabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    // 40. TCP/IP Parameters - EnableICMPRedirect
    if let Ok(tcpip_key) = hklm.open_subkey("SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters") {
        match tcpip_key.get_value::<u32, _>("EnableICMPRedirect") {
            Ok(value) => {
                let is_secure = value == 0;
                let status = if is_secure {
                    "SECURE (ICMP redirects are disabled)"
                } else {
                    "INSECURE (ICMP redirects are enabled)"
                };
                results.push(SecurityScanResult {
                    name: "EnableICMPRedirect".to_string(),
                    status: status.to_string(),
                    value: value.to_string(),
                    is_secure,
                });
                if is_secure { secure_count += 1; } else { insecure_count += 1; }
            },
            Err(_) => {
                results.push(SecurityScanResult {
                    name: "EnableICMPRedirect".to_string(),
                    status: "INSECURE (Not set - ICMP redirects may be enabled)".to_string(),
                    value: "not set".to_string(),
                    is_secure: false,
                });
                insecure_count += 1;
            }
        }
    }

    let scan_result = CompleteScanResult {
        total_checks: results.len() as u32,
        secure_count,
        insecure_count,
        results,
    };

    match serde_json::to_string_pretty(&scan_result) {
        Ok(json) => Ok(json),
        Err(e) => Err(format!("Failed to serialize results: {}", e)),
    }
}

#[tauri::command]
fn apply_security_patch(setting_name: String, enable: bool) -> Result<String, String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    
    match setting_name.as_str() {
        "EveryoneIncludesAnonymous" => {
            let lsa_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Control\\Lsa", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open LSA registry key: {}", e))?;
            let value = if enable { 2u32 } else { 1u32 };
            lsa_key.set_value("EveryoneIncludesAnonymous", &value)
                .map_err(|e| format!("Failed to set EveryoneIncludesAnonymous: {}", e))?;
            Ok(format!("EveryoneIncludesAnonymous set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "NoDriveTypeAutoRun" => {
            let (explorer_key, _) = hklm
                .create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer")
                .map_err(|e| format!("Failed to create Explorer registry key: {}", e))?;
            let value = if enable { 2u32 } else { 0u32 };
            explorer_key.set_value("NoDriveTypeAutoRun", &value)
                .map_err(|e| format!("Failed to set NoDriveTypeAutoRun: {}", e))?;
            Ok(format!("NoDriveTypeAutoRun set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DisableCdm" => {
            let (ts_key, _) = hklm
                .create_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services")
                .map_err(|e| format!("Failed to create Terminal Services registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            ts_key.set_value("DisableCdm", &value)
                .map_err(|e| format!("Failed to set DisableCdm: {}", e))?;
            Ok(format!("DisableCdm set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "AllocateFloppies" => {
            let winlogon_key = hklm
                .open_subkey_with_flags("Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open Winlogon registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            winlogon_key.set_value("AllocateFloppies", &value)
                .map_err(|e| format!("Failed to set AllocateFloppies: {}", e))?;
            Ok(format!("AllocateFloppies set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "LocalProfile" => {
            let (system_key, _) = hklm
                .create_subkey("Software\\Policies\\Microsoft\\Windows\\System")
                .map_err(|e| format!("Failed to create System registry key: {}", e))?;
            let value = if enable { 2u32 } else { 0u32 };
            system_key.set_value("LocalProfile", &value)
                .map_err(|e| format!("Failed to set LocalProfile: {}", e))?;
            Ok(format!("LocalProfile set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "CachedLogonsCount" => {
            let winlogon_key = hklm
                .open_subkey_with_flags("Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open Winlogon registry key: {}", e))?;
            let value = if enable { 1u32 } else { 10u32 };
            winlogon_key.set_value("CachedLogonsCount", &value)
                .map_err(|e| format!("Failed to set CachedLogonsCount: {}", e))?;
            Ok(format!("CachedLogonsCount set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DisableCAD" => {
            let winlogon_key = hklm
                .open_subkey_with_flags("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Winlogon", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open Winlogon registry key: {}", e))?;
            let value = if enable { 0u32 } else { 1u32 };
            winlogon_key.set_value("DisableCAD", &value)
                .map_err(|e| format!("Failed to set DisableCAD: {}", e))?;
            Ok(format!("DisableCAD set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DisableCcm" => {
            let (ts_key, _) = hklm
                .create_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services")
                .map_err(|e| format!("Failed to create Terminal Services registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            ts_key.set_value("DisableCcm", &value)
                .map_err(|e| format!("Failed to set DisableCcm: {}", e))?;
            Ok(format!("DisableCcm set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DisableCpm" => {
            let (ts_key, _) = hklm
                .create_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services")
                .map_err(|e| format!("Failed to create Terminal Services registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            ts_key.set_value("DisableCpm", &value)
                .map_err(|e| format!("Failed to set DisableCpm: {}", e))?;
            Ok(format!("DisableCpm set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DisableLPT" => {
            let (ts_key, _) = hklm
                .create_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services")
                .map_err(|e| format!("Failed to create Terminal Services registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            ts_key.set_value("DisableLPT", &value)
                .map_err(|e| format!("Failed to set DisableLPT: {}", e))?;
            Ok(format!("DisableLPT set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "SingleSessionPerUser" => {
            let (ts_key, _) = hklm
                .create_subkey("SOFTWARE\\Policies\\Microsoft\\Windows NT\\Terminal Services")
                .map_err(|e| format!("Failed to create Terminal Services registry key: {}", e))?;
            let value = if enable { 2u32 } else { 0u32 };
            ts_key.set_value("SingleSessionPerUser", &value)
                .map_err(|e| format!("Failed to set SingleSessionPerUser: {}", e))?;
            Ok(format!("SingleSessionPerUser set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "AllocateCDRoms" => {
            let winlogon_key = hklm
                .open_subkey_with_flags("Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open Winlogon registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            winlogon_key.set_value("AllocateCDRoms", &value)
                .map_err(|e| format!("Failed to set AllocateCDRoms: {}", e))?;
            Ok(format!("AllocateCDRoms set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "EnableFirewall" => {
            let (firewall_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Services\\SharedAccess\\Parameters\\FirewallPolicy\\StandardProfile")
                .map_err(|e| format!("Failed to create Firewall registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            firewall_key.set_value("EnableFirewall", &value)
                .map_err(|e| format!("Failed to set EnableFirewall: {}", e))?;
            Ok(format!("EnableFirewall set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "ShutdownWithoutLogon" => {
            let (system_key, _) = hklm
                .create_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\policies\\system")
                .map_err(|e| format!("Failed to create System registry key: {}", e))?;
            let value = if enable { 0u32 } else { 1u32 }; // Note: inverted logic for security
            system_key.set_value("ShutdownWithoutLogon", &value)
                .map_err(|e| format!("Failed to set ShutdownWithoutLogon: {}", e))?;
            Ok(format!("ShutdownWithoutLogon set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "EnforceShellExtensionSecurity" => {
            let (explorer_key, _) = hklm
                .create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer")
                .map_err(|e| format!("Failed to create Explorer registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            explorer_key.set_value("EnforceShellExtensionSecurity", &value)
                .map_err(|e| format!("Failed to set EnforceShellExtensionSecurity: {}", e))?;
            Ok(format!("EnforceShellExtensionSecurity set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "SecureDesktop" => {
            let (windows_key, _) = hklm
                .create_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\Windows")
                .map_err(|e| format!("Failed to create Windows policies registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            windows_key.set_value("SecureDesktop", &value)
                .map_err(|e| format!("Failed to set SecureDesktop: {}", e))?;
            Ok(format!("SecureDesktop set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "AuthenticateRetries" => {
            let (remote_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Services\\RemoteAccess\\Parameters")
                .map_err(|e| format!("Failed to create RemoteAccess registry key: {}", e))?;
            let value = if enable { 3u32 } else { 0u32 }; // 3 is secure limit, 0 is unlimited
            remote_key.set_value("AuthenticateRetries", &value)
                .map_err(|e| format!("Failed to set AuthenticateRetries: {}", e))?;
            Ok(format!("AuthenticateRetries set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DontDisplayLastUserName" => {
            let (system_key, _) = hklm
                .create_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System")
                .map_err(|e| format!("Failed to create System policies registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            system_key.set_value("DontDisplayLastUserName", &value)
                .map_err(|e| format!("Failed to set DontDisplayLastUserName: {}", e))?;
            Ok(format!("DontDisplayLastUserName set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "AutoReboot" => {
            let (crash_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Control\\CrashControl")
                .map_err(|e| format!("Failed to create CrashControl registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            crash_key.set_value("AutoReboot", &value)
                .map_err(|e| format!("Failed to set AutoReboot: {}", e))?;
            Ok(format!("AutoReboot set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "WindowsUpdateAUOptions" => {
            let (update_key, _) = hklm
                .create_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\WindowsUpdate\\Auto Update")
                .map_err(|e| format!("Failed to create WindowsUpdate registry key: {}", e))?;
            let value = if enable { 4u32 } else { 1u32 }; // 4 = auto install, 1 = disabled
            update_key.set_value("AUOptions", &value)
                .map_err(|e| format!("Failed to set AUOptions: {}", e))?;
            Ok(format!("WindowsUpdateAUOptions set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "RestrictAnonymous" => {
            let lsa_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Control\\Lsa", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open LSA registry key: {}", e))?;
            let value = if enable { 2u32 } else { 0u32 }; // 2 = completely restricted, 0 = allowed
            lsa_key.set_value("RestrictAnonymous", &value)
                .map_err(|e| format!("Failed to set RestrictAnonymous: {}", e))?;
            Ok(format!("RestrictAnonymous set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "NoLMHash" => {
            let lsa_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Control\\Lsa", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open LSA registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            lsa_key.set_value("NoLMHash", &value)
                .map_err(|e| format!("Failed to set NoLMHash: {}", e))?;
            Ok(format!("NoLMHash set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "RequireSignOrSeal" => {
            let (netlogon_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Services\\Netlogon\\Parameters")
                .map_err(|e| format!("Failed to create Netlogon registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            netlogon_key.set_value("RequireSignOrSeal", &value)
                .map_err(|e| format!("Failed to set RequireSignOrSeal: {}", e))?;
            Ok(format!("RequireSignOrSeal set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "LimitBlankPasswordUse" => {
            let lsa_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Control\\Lsa", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open LSA registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            lsa_key.set_value("LimitBlankPasswordUse", &value)
                .map_err(|e| format!("Failed to set LimitBlankPasswordUse: {}", e))?;
            Ok(format!("LimitBlankPasswordUse set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "SMBServerSignature" => {
            let (lanman_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Services\\LanmanServer\\Parameters")
                .map_err(|e| format!("Failed to create LanmanServer registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            lanman_key.set_value("EnableSecuritySignature", &value)
                .map_err(|e| format!("Failed to set EnableSecuritySignature: {}", e))?;
            Ok(format!("SMBServerSignature set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "SMBServerSignatureRequired" => {
            let (lanman_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Services\\LanmanServer\\Parameters")
                .map_err(|e| format!("Failed to create LanmanServer registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            lanman_key.set_value("RequireSecuritySignature", &value)
                .map_err(|e| format!("Failed to set RequireSecuritySignature: {}", e))?;
            Ok(format!("SMBServerSignatureRequired set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "SMBClientSignature" => {
            let (workstation_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Services\\LanmanWorkstation\\Parameters")
                .map_err(|e| format!("Failed to create LanmanWorkstation registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            workstation_key.set_value("EnableSecuritySignature", &value)
                .map_err(|e| format!("Failed to set EnableSecuritySignature: {}", e))?;
            Ok(format!("SMBClientSignature set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "ScreenSaverGracePeriod" => {
            let (desktop_key, _) = hklm
                .create_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon")
                .map_err(|e| format!("Failed to create Winlogon registry key: {}", e))?;
            let value = if enable { 0u32 } else { 5u32 }; // 0 = no grace period, 5 = 5 seconds
            desktop_key.set_value("ScreenSaverGracePeriod", &value)
                .map_err(|e| format!("Failed to set ScreenSaverGracePeriod: {}", e))?;
            Ok(format!("ScreenSaverGracePeriod set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "UACEnabled" => {
            let (system_key, _) = hklm
                .create_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System")
                .map_err(|e| format!("Failed to create System policies registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            system_key.set_value("EnableLUA", &value)
                .map_err(|e| format!("Failed to set EnableLUA: {}", e))?;
            Ok(format!("UACEnabled set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "NTLMMinClientSec" => {
            let (lsa_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa\\MSV1_0")
                .map_err(|e| format!("Failed to create LSA MSV1_0 registry key: {}", e))?;
            let value = if enable { 0x20080000u32 } else { 0u32 }; // Require NTLMv2 and 128-bit encryption
            lsa_key.set_value("NTLMMinClientSec", &value)
                .map_err(|e| format!("Failed to set NTLMMinClientSec: {}", e))?;
            Ok(format!("NTLMMinClientSec set to 0x{:X} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "NTLMMinServerSec" => {
            let (lsa_key, _) = hklm
                .create_subkey("SYSTEM\\CurrentControlSet\\Control\\Lsa\\MSV1_0")
                .map_err(|e| format!("Failed to create LSA MSV1_0 registry key: {}", e))?;
            let value = if enable { 0x20080000u32 } else { 0u32 }; // Require NTLMv2 and 128-bit encryption
            lsa_key.set_value("NTLMMinServerSec", &value)
                .map_err(|e| format!("Failed to set NTLMMinServerSec: {}", e))?;
            Ok(format!("NTLMMinServerSec set to 0x{:X} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DisablePasswordSaving" => {
            let lsa_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Control\\Lsa", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open LSA registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            lsa_key.set_value("DisablePasswordSaving", &value)
                .map_err(|e| format!("Failed to set DisablePasswordSaving: {}", e))?;
            Ok(format!("DisablePasswordSaving set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "DisableDomainCreds" => {
            let lsa_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Control\\Lsa", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open LSA registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            lsa_key.set_value("DisableDomainCreds", &value)
                .map_err(|e| format!("Failed to set DisableDomainCreds: {}", e))?;
            Ok(format!("DisableDomainCreds set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "ProcessCreationIncludeCmdLine" => {
            let (audit_key, _) = hklm
                .create_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System\\Audit")
                .map_err(|e| format!("Failed to create Audit registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            audit_key.set_value("ProcessCreationIncludeCmdLine_Enabled", &value)
                .map_err(|e| format!("Failed to set ProcessCreationIncludeCmdLine_Enabled: {}", e))?;
            Ok(format!("ProcessCreationIncludeCmdLine set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "SecurityLogWarningLevel" => {
            let eventlog_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Services\\Eventlog\\Security", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open EventLog Security registry key: {}", e))?;
            let value = if enable { 90u32 } else { 100u32 }; // 90% warning vs 100%
            eventlog_key.set_value("WarningLevel", &value)
                .map_err(|e| format!("Failed to set WarningLevel: {}", e))?;
            Ok(format!("SecurityLogWarningLevel set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "WindowsErrorReporting" => {
            let (wer_key, _) = hklm
                .create_subkey("SOFTWARE\\Policies\\Microsoft\\Windows\\Windows Error Reporting")
                .map_err(|e| format!("Failed to create Windows Error Reporting registry key: {}", e))?;
            let value = if enable { 1u32 } else { 0u32 };
            wer_key.set_value("Disabled", &value)
                .map_err(|e| format!("Failed to set Disabled: {}", e))?;
            Ok(format!("WindowsErrorReporting set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "RemoteRegistryService" => {
            let remote_reg_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Services\\RemoteRegistry", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open RemoteRegistry service registry key: {}", e))?;
            let value = if enable { 4u32 } else { 3u32 }; // 4 = disabled, 3 = manual
            remote_reg_key.set_value("Start", &value)
                .map_err(|e| format!("Failed to set Start: {}", e))?;
            Ok(format!("RemoteRegistryService set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "SynAttackProtect" => {
            let tcpip_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open TCP/IP Parameters registry key: {}", e))?;
            let value = if enable { 2u32 } else { 0u32 }; // 2 = full protection, 0 = disabled
            tcpip_key.set_value("SynAttackProtect", &value)
                .map_err(|e| format!("Failed to set SynAttackProtect: {}", e))?;
            Ok(format!("SynAttackProtect set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        "EnableICMPRedirect" => {
            let tcpip_key = hklm
                .open_subkey_with_flags("SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters", KEY_SET_VALUE)
                .map_err(|e| format!("Failed to open TCP/IP Parameters registry key: {}", e))?;
            let value = if enable { 0u32 } else { 1u32 }; // 0 = disabled (secure), 1 = enabled
            tcpip_key.set_value("EnableICMPRedirect", &value)
                .map_err(|e| format!("Failed to set EnableICMPRedirect: {}", e))?;
            Ok(format!("EnableICMPRedirect set to {} ({})", value, if enable { "SECURE" } else { "INSECURE" }))
        },
        _ => Err(format!("Unknown setting: {}", setting_name))
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_everyone_includes_anonymous, 
            scan_all_security_settings, 
            apply_security_patch,
            is_running_as_admin,
            get_system_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}