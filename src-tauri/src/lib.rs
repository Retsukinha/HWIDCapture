use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Debug, Deserialize)]
struct RawHardware {
    #[serde(rename = "CapturedAt")]
    captured_at: Option<String>,
    #[serde(rename = "ComputerName")]
    computer_name: Option<String>,
    #[serde(rename = "MachineGuid")]
    machine_guid: Option<String>,
    #[serde(rename = "SystemUuid")]
    system_uuid: Option<String>,
    #[serde(rename = "BiosSerial")]
    bios_serial: Option<String>,
    #[serde(rename = "BaseboardSerial")]
    baseboard_serial: Option<String>,
    #[serde(rename = "ProcessorId")]
    processor_id: Option<String>,
    #[serde(rename = "SystemDrive")]
    system_drive: Option<String>,
    #[serde(rename = "VolumeSerial")]
    volume_serial: Option<String>,
    #[serde(rename = "OperatingSystem")]
    operating_system: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct HwidReport {
    captured_at: String,
    hwid: String,
    computer_name: String,
    machine_guid: String,
    system_uuid: String,
    bios_serial: String,
    baseboard_serial: String,
    processor_id: String,
    system_drive: String,
    volume_serial: String,
    operating_system: String,
}

fn cleaned(value: Option<String>) -> String {
    let value = value.unwrap_or_default().trim().to_string();
    let normalized = value.to_ascii_uppercase();
    let placeholders = [
        "TO BE FILLED BY O.E.M.",
        "TO BE FILLED BY OEM",
        "DEFAULT STRING",
        "SYSTEM SERIAL NUMBER",
        "NONE",
        "UNKNOWN",
        "NOT SPECIFIED",
        "00000000-0000-0000-0000-000000000000",
        "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF",
    ];

    if value.is_empty() || placeholders.contains(&normalized.as_str()) {
        String::new()
    } else {
        value
    }
}

fn display(value: &str) -> String {
    if value.is_empty() {
        "Não disponível".to_string()
    } else {
        value.to_string()
    }
}

fn composite_hwid(fields: &[(&str, &str)]) -> Result<String, String> {
    let canonical = fields
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| {
            let normalized = value
                .trim()
                .to_ascii_uppercase()
                .chars()
                .filter(|character| !character.is_whitespace())
                .collect::<String>();
            format!("{name}={normalized}")
        })
        .collect::<Vec<_>>()
        .join("|");

    if canonical.is_empty() {
        return Err("Nenhum identificador de hardware pôde ser lido nesta máquina.".to_string());
    }

    let digest = Sha256::digest(canonical.as_bytes());
    Ok(digest.iter().map(|byte| format!("{byte:02X}")).collect())
}

#[cfg(target_os = "windows")]
fn collect_raw_hardware() -> Result<RawHardware, String> {
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    const SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
$OutputEncoding = [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$bios = Get-CimInstance Win32_BIOS | Select-Object -First 1
$board = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$product = Get-CimInstance Win32_ComputerSystemProduct | Select-Object -First 1
$os = Get-CimInstance Win32_OperatingSystem | Select-Object -First 1
$driveId = $env:SystemDrive
$volume = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$driveId'" | Select-Object -First 1
$machineGuid = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Cryptography').MachineGuid
[ordered]@{
  CapturedAt = (Get-Date).ToUniversalTime().ToString('o')
  ComputerName = [string]$env:COMPUTERNAME
  MachineGuid = [string]$machineGuid
  SystemUuid = [string]$product.UUID
  BiosSerial = [string]$bios.SerialNumber
  BaseboardSerial = [string]$board.SerialNumber
  ProcessorId = [string]$cpu.ProcessorId
  SystemDrive = [string]$driveId
  VolumeSerial = [string]$volume.VolumeSerialNumber
  OperatingSystem = (([string]$os.Caption).Trim() + ' ' + ([string]$os.Version).Trim()).Trim()
} | ConvertTo-Json -Compress
"#;

    let output = Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            SCRIPT,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| format!("Não foi possível iniciar a leitura do Windows: {error}"))?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if error.is_empty() {
            "O Windows não permitiu consultar os identificadores desta máquina.".to_string()
        } else {
            format!("Falha ao consultar os identificadores: {error}")
        });
    }

    let json = String::from_utf8_lossy(&output.stdout);
    let json = json.trim().trim_start_matches('\u{feff}');
    serde_json::from_str(json)
        .map_err(|error| format!("A resposta do Windows não pôde ser interpretada: {error}"))
}

#[cfg(not(target_os = "windows"))]
fn collect_raw_hardware() -> Result<RawHardware, String> {
    Err("Este aplicativo foi desenvolvido exclusivamente para Windows.".to_string())
}

fn build_report(raw: RawHardware) -> Result<HwidReport, String> {
    let machine_guid = cleaned(raw.machine_guid);
    let system_uuid = cleaned(raw.system_uuid);
    let bios_serial = cleaned(raw.bios_serial);
    let baseboard_serial = cleaned(raw.baseboard_serial);
    let processor_id = cleaned(raw.processor_id);
    let volume_serial = cleaned(raw.volume_serial);

    let hwid = composite_hwid(&[
        ("MACHINE_GUID", &machine_guid),
        ("SYSTEM_UUID", &system_uuid),
        ("BIOS_SERIAL", &bios_serial),
        ("BASEBOARD_SERIAL", &baseboard_serial),
        ("PROCESSOR_ID", &processor_id),
        ("VOLUME_SERIAL", &volume_serial),
    ])?;

    Ok(HwidReport {
        captured_at: display(&cleaned(raw.captured_at)),
        hwid,
        computer_name: display(&cleaned(raw.computer_name)),
        machine_guid: display(&machine_guid),
        system_uuid: display(&system_uuid),
        bios_serial: display(&bios_serial),
        baseboard_serial: display(&baseboard_serial),
        processor_id: display(&processor_id),
        system_drive: display(&cleaned(raw.system_drive)),
        volume_serial: display(&volume_serial),
        operating_system: display(&cleaned(raw.operating_system)),
    })
}

#[tauri::command]
async fn capture_hwid() -> Result<HwidReport, String> {
    tauri::async_runtime::spawn_blocking(|| collect_raw_hardware().and_then(build_report))
        .await
        .map_err(|error| format!("A captura foi interrompida: {error}"))?
}

#[tauri::command]
fn save_report(path: String, content: String) -> Result<(), String> {
    fs::write(path, content).map_err(|error| format!("Erro ao gravar o relatório: {error}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![capture_hwid, save_report])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o HWID Capture");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_firmware_placeholders() {
        assert_eq!(cleaned(Some("To Be Filled By O.E.M.".into())), "");
        assert_eq!(cleaned(Some("  ABC-123  ".into())), "ABC-123");
    }

    #[test]
    fn composite_hash_is_stable_and_uppercase() {
        let first = composite_hwid(&[("A", "abc 123"), ("B", "xyz")]).unwrap();
        let second = composite_hwid(&[("A", "ABC123"), ("B", "XYZ")]).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
        assert!(first.chars().all(|character| character.is_ascii_hexdigit()));
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn captures_current_windows_machine_without_exposing_values() {
        let report = build_report(collect_raw_hardware().expect("Windows hardware query failed"))
            .expect("HWID generation failed");
        assert_eq!(report.hwid.len(), 64);
        assert_ne!(report.computer_name, "Não disponível");
        assert_ne!(report.operating_system, "Não disponível");
    }
}
