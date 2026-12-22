//! Por que o aparelho não está conectado. "Desconectado" sozinho não ajuda: um aparelho que o
//! sistema enxerga no USB, mas não conseguiu ativar (erro -71 no `journalctl -k`), pede outro cabo
//! ou outra porta, e não mais cliques em "Reconectar".
use crate::error::UsbError;
use serde::{Deserialize, Serialize};

/// Motivo de não haver conexão, do que o serviço consegue ver.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Absence {
    /// Nenhum aparelho conhecido no USB (cabo fora, ou ainda não procurado).
    #[default]
    Unplugged,
    /// O aparelho está no USB, mas sem a interface HID: o sistema não conseguiu configurá-lo.
    /// Quase sempre cabo, porta ou hub; acontece com `can't set config` / `error -71` no kernel.
    NoHid,
    /// A interface HID existe, mas não abriu (em geral falta permissão: regra udev).
    OpenFailed,
}

impl Absence {
    /// Nome fixo, o mesmo do JSON (`"no-hid"`), para o status em texto do editor.
    pub fn name(self) -> &'static str {
        match self {
            Absence::Unplugged => "unplugged",
            Absence::NoHid => "no-hid",
            Absence::OpenFailed => "open-failed",
        }
    }

    /// O inverso de `name`; texto desconhecido (serviço mais novo) vira `Unplugged`.
    pub fn from_name(name: &str) -> Absence {
        match name {
            "no-hid" => Absence::NoHid,
            "open-failed" => Absence::OpenFailed,
            _ => Absence::Unplugged,
        }
    }

    /// Classifica a falha ao abrir. `on_usb` diz se um aparelho conhecido aparece no barramento.
    pub(super) fn of(error: &UsbError, on_usb: bool) -> Absence {
        match error {
            UsbError::NotFound if on_usb => Absence::NoHid,
            UsbError::NotFound => Absence::Unplugged,
            _ => Absence::OpenFailed,
        }
    }

    /// Linha do log ao entrar neste estado (uma vez, não a cada tentativa).
    pub(super) fn log_line(self) -> &'static str {
        match self {
            Absence::Unplugged => "aparelho ausente; aguardando",
            Absence::NoHid => {
                "aparelho no USB, mas sem interface HID: o sistema não conseguiu ativá-lo \
                 (veja `journalctl -k`; cabo, porta ou hub)"
            }
            Absence::OpenFailed => "aparelho encontrado, mas não abriu",
        }
    }
}

/// Pasta dos aparelhos USB no Linux.
#[cfg(target_os = "linux")]
const SYSFS_USB: &str = "/sys/bus/usb/devices";

/// Algum aparelho com VID:PID conhecido está no barramento USB, com ou sem interface HID.
/// Fora do Linux não há como saber sem a HID, e a resposta é `false`.
pub(super) fn known_device_on_usb() -> bool {
    #[cfg(target_os = "linux")]
    {
        on_usb_in(std::path::Path::new(SYSFS_USB), &crate::device::known_ids())
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Procura em `root` (formato de `/sys/bus/usb/devices`) um aparelho cujo `idVendor`/`idProduct`
/// esteja em `known`. As interfaces (`1-3:1.0`) não têm esses arquivos e ficam de fora sozinhas.
#[cfg(any(target_os = "linux", test))]
fn on_usb_in(root: &std::path::Path, known: &[(u16, u16)]) -> bool {
    let Ok(entries) = std::fs::read_dir(root) else {
        return false;
    };
    let hex = |dir: &std::path::Path, file: &str| {
        let text = std::fs::read_to_string(dir.join(file)).ok()?;
        u16::from_str_radix(text.trim(), 16).ok()
    };
    entries.flatten().any(|entry| {
        let dir = entry.path();
        match (hex(&dir, "idVendor"), hex(&dir, "idProduct")) {
            (Some(vid), Some(pid)) => known.contains(&(vid, pid)),
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AKP153E: (u16, u16) = (0x0300, 0x3010);

    fn fake_sysfs(devices: &[(&str, &str, &str)]) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "keyforge-sysfs-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        for (name, vid, pid) in devices {
            let dir = root.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("idVendor"), format!("{vid}\n")).unwrap();
            std::fs::write(dir.join("idProduct"), format!("{pid}\n")).unwrap();
        }
        // Interface sem idVendor, como as de verdade ("1-3:1.0"; o Windows não aceita ":" no nome).
        let interface = if cfg!(windows) { "1-3_1.0" } else { "1-3:1.0" };
        std::fs::create_dir_all(root.join(interface)).unwrap();
        root
    }

    #[test]
    fn a_known_device_on_the_bus_is_found_and_others_are_not() {
        let root = fake_sysfs(&[("1-3", "0300", "3010"), ("1-4", "046d", "c52b")]);
        assert!(on_usb_in(&root, &[AKP153E]));
        assert!(!on_usb_in(&root, &[(0x33C3, 0x6677)]));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_sysfs_means_not_on_the_bus() {
        let root = std::env::temp_dir().join("keyforge-sysfs-que-nao-existe");
        assert!(!on_usb_in(&root, &[AKP153E]));
    }

    #[test]
    fn the_failure_and_the_bus_decide_the_reason() {
        assert_eq!(Absence::of(&UsbError::NotFound, false), Absence::Unplugged);
        assert_eq!(Absence::of(&UsbError::NotFound, true), Absence::NoHid);
        assert_eq!(Absence::of(&UsbError::NoProfile, true), Absence::OpenFailed);
    }

    #[test]
    fn names_round_trip_and_match_the_json() {
        for a in [Absence::Unplugged, Absence::NoHid, Absence::OpenFailed] {
            assert_eq!(Absence::from_name(a.name()), a);
            assert_eq!(serde_json::to_value(a).unwrap(), a.name());
        }
        assert_eq!(Absence::from_name("algo-novo"), Absence::Unplugged);
    }
}
