//! Executor das ações das teclas que saem do aparelho: atalhos, programas, sites, webhooks,
//! sons, comandos e OBS. Navegação (página, perfil, mixer) e brilho são do estado do serviço
//! (`service::runtime`) e nunca chegam aqui.
//!
//! Tudo roda no runtime tokio recebido; o que bloqueia (teclado, processos) vai para
//! `spawn_blocking`. Erros não sobem: vão para o log, porque uma tecla não tem a quem avisar.
use crate::config::schema::{AppConfig, ButtonAction, SoundBanks};
use crate::obs::ObsCall;
use crate::platform::{hide_console, spawn_detached};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Maior pausa aceita num passo `Delay`; valores maiores são cortados.
pub const MAX_DELAY_MS: u64 = 60_000;

/// Programa que abre uma URL no navegador padrão. No Windows, o Explorer, não o `cmd /C start`:
/// o `cmd` trata `&` da URL como separador de comandos. No Linux, o `xdg-open`.
#[cfg(windows)]
pub const URL_OPENER: &str = "explorer";
#[cfg(not(windows))]
pub const URL_OPENER: &str = "xdg-open";

/// Endereço que "abrir site" aceita: http ou https, com algo depois do esquema.
pub fn is_web_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    ["http://", "https://"]
        .iter()
        .any(|scheme| lower.len() > scheme.len() && lower.starts_with(scheme))
}
/// Maior texto que `TypeText` digita de uma vez.
pub const MAX_TYPE_CHARS: usize = 2_000;

/// Executa ações assíncronas. Navegação (página, perfil, mixer) é tratada pelo estado do serviço;
/// dentro de uma multi-ação ela é ignorada.
#[derive(Clone)]
pub struct Executor {
    rt: tokio::runtime::Handle,
    http: reqwest::Client,
    /// No serviço: a conexão com o OBS. No editor é `None` e o pedido vai ao serviço pela porta.
    obs: Option<std::sync::mpsc::Sender<ObsCall>>,
}

impl Executor {
    pub fn new(rt: tokio::runtime::Handle) -> Self {
        Self {
            rt,
            http: reqwest::Client::new(),
            obs: None,
        }
    }

    /// Executor do serviço: as teclas do OBS vão para a conexão dele.
    pub fn with_obs(mut self, obs: std::sync::mpsc::Sender<ObsCall>) -> Self {
        self.obs = Some(obs);
        self
    }

    /// Dispara `action` sem esperar. `cfg` é a config de onde a ação veio: dela saem os bancos
    /// de som, lidos na hora (um banco editado vale já no próximo toque, sem cópia desatualizada).
    pub fn run(&self, action: ButtonAction, cfg: &AppConfig) {
        let banks = if action.plays_sound_bank() {
            cfg.sound_banks()
        } else {
            SoundBanks::new()
        };
        let this = self.clone();
        self.rt
            .spawn(async move { this.run_step(action, &banks).await });
    }

    /// Executa uma ação e espera terminar (menos `LaunchApp`, que só dispara o programa), para
    /// que os passos de uma multi-ação saiam na ordem.
    async fn run_step(&self, action: ButtonAction, banks: &SoundBanks) {
        match action {
            ButtonAction::Hotkey { keys } => {
                run_blocking("hotkey", move || hotkey(&keys)).await;
            }
            ButtonAction::MediaKey { key } if key == crate::config::schema::MIC_MUTE_KEY => {
                run_blocking("microfone", || {
                    crate::platform::audio::toggle_mic_mute().map_err(|e| e.to_string())
                })
                .await;
            }
            ButtonAction::MediaKey { key } => {
                run_blocking("media", move || hotkey(&[key])).await;
            }
            ButtonAction::TypeText { text } => {
                run_blocking("texto", move || type_text(&text)).await;
            }
            ButtonAction::LaunchApp { path, args } => {
                let spawned = tokio::task::spawn_blocking(move || {
                    // Sem console: o serviço não tem janela, e um programa de console abriria uma do nada.
                    // Programas com janela própria não são afetados.
                    let mut cmd = std::process::Command::new(&path);
                    spawn_detached(hide_console(cmd.args(&args)))
                        .map_err(|e| format!("launch {path}: {e}"))
                })
                .await;
                if let Ok(Err(e)) = spawned {
                    log::error!("{e}");
                }
            }
            ButtonAction::OpenUrl { url } => {
                // Só endereços da web: um perfil importado não abre `file://` nem outros esquemas.
                if !is_web_url(&url) {
                    log::error!("abrir site: endereço recusado {}", loggable_url(&url));
                    return;
                }
                let spawned = tokio::task::spawn_blocking(move || {
                    let mut cmd = std::process::Command::new(URL_OPENER);
                    spawn_detached(hide_console(cmd.arg(&url)))
                        .map_err(|e| format!("abrir site: {e}"))
                })
                .await;
                if let Ok(Err(e)) = spawned {
                    log::error!("{e}");
                }
            }
            ButtonAction::HttpWebhook { url, method, body } => {
                let Some(m) = webhook_method(&method) else {
                    log::error!("webhook {}: método inválido {method:?}", loggable_url(&url));
                    return;
                };
                let shown = loggable_url(&url);
                let mut r = self
                    .http
                    .request(m, &url)
                    .timeout(std::time::Duration::from_secs(10));
                if let Some(b) = body {
                    r = r.body(b);
                }
                match r.send().await {
                    Ok(x) => log::info!("webhook {shown}: {}", x.status()),
                    Err(e) => log::error!("webhook {shown}: {}", e.without_url()),
                }
            }
            ButtonAction::MultiAction { steps } => {
                for step in steps {
                    // Box::pin: função assíncrona recursiva.
                    Box::pin(self.run_step(step, banks)).await;
                }
            }
            ButtonAction::Delay { ms } => {
                tokio::time::sleep(std::time::Duration::from_millis(ms.min(MAX_DELAY_MS))).await;
            }
            ButtonAction::PlaySound { path } => {
                spawn_sound(path, None).await;
            }
            ButtonAction::RunCommand { command } => {
                let spawned = tokio::task::spawn_blocking(move || run_command(&command)).await;
                if let Ok(Err(e)) = spawned {
                    log::error!("comando: {e}");
                }
            }
            ButtonAction::Obs { command, target } => {
                let call = ObsCall { command, target };
                match &self.obs {
                    Some(obs) => {
                        let _ = obs.send(call);
                    }
                    // Editor ("Testar"): quem fala com o OBS é o serviço.
                    None => {
                        let line = call.control_line();
                        let _ = tokio::task::spawn_blocking(move || {
                            crate::platform::shell::send(&line)
                        })
                        .await;
                    }
                }
            }
            ButtonAction::PlaySoundBank {
                bank,
                index,
                volume,
            } => match banks.get(&bank).and_then(|sounds| sounds.get(index)) {
                Some(path) => spawn_sound(path.clone(), Some(volume)).await,
                None => log::error!("som: banco {bank:?} não tem o som {}", index + 1),
            },
            ButtonAction::StopAllSounds => {
                let _ = tokio::task::spawn_blocking(stop_all_sounds).await;
            }
            ButtonAction::None
            | ButtonAction::Brightness { .. }
            | ButtonAction::Clock
            | ButtonAction::Monitor { .. }
            | ButtonAction::SwitchPage { .. }
            | ButtonAction::SwitchProfile { .. }
            | ButtonAction::NextPage
            | ButtonAction::PreviousPage
            | ButtonAction::OpenMixer
            | ButtonAction::PressHold { .. }
            | ButtonAction::DoubleTap { .. }
            | ButtonAction::SoundBank { .. } => {}
        }
    }
}

/// Toca o som fora das threads async e registra o erro, se houver.
async fn spawn_sound(path: String, volume: Option<f32>) {
    let played = tokio::task::spawn_blocking(move || play_sound(&path, volume)).await;
    if let Ok(Err(e)) = played {
        log::error!("som: {e}");
    }
}

/// Programas que tocam som no Linux, na ordem de preferência: o `pw-play` (PipeWire) e o
/// `paplay` (PulseAudio).
#[cfg(not(windows))]
const SOUND_PLAYERS: [&str; 2] = ["pw-play", "paplay"];

/// Volume máximo do `paplay` (o `PA_VOLUME_NORM`; o `pw-play` usa 0.0 a 1.0).
#[cfg(not(windows))]
const PAPLAY_VOLUME_NORM: f32 = 65_536.0;

/// Argumento de volume de cada tocador, com `volume` já limitado a 0.0..=1.0.
#[cfg(not(windows))]
fn volume_arg(player: &str, volume: f32) -> String {
    if player == "paplay" {
        format!("--volume={}", (volume * PAPLAY_VOLUME_NORM).round() as u32)
    } else {
        format!("--volume={volume:.3}")
    }
}

/// Toca o arquivo sem esperar terminar. `volume` (0.0 a 1.0) vale no Linux; `None` = volume
/// normal. No Windows toca pelo `SoundPlayer` do .NET (só WAV, sem volume).
fn play_sound(path: &str, volume: Option<f32>) -> Result<(), String> {
    let path = path.trim();
    if path.is_empty() || !std::path::Path::new(path).is_file() {
        return Err(format!("arquivo de som não encontrado: {path}"));
    }
    #[cfg(windows)]
    {
        let _ = volume;
        // Aspas simples do PowerShell: uma aspa no caminho vira duas.
        let quoted = path.replace('\'', "''");
        let script = format!("(New-Object Media.SoundPlayer '{quoted}').PlaySync()");
        let mut cmd = std::process::Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
        spawn_detached(hide_console(&mut cmd))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let volume = volume.map(|v| v.clamp(0.0, 1.0));
        let mut last = String::new();
        for player in SOUND_PLAYERS {
            let mut cmd = std::process::Command::new(player);
            if let Some(v) = volume {
                cmd.arg(volume_arg(player, v));
            }
            match spawn_detached(cmd.arg(path)) {
                Ok(_) => return Ok(()),
                Err(e) => last = format!("{player}: {e}"),
            }
        }
        Err(format!("nenhum tocador (pw-play, paplay): {last}"))
    }
}

/// Para os sons em andamento (botão de pânico do soundboard). No Linux encerra os processos dos
/// tocadores do usuário; no Windows o `SoundPlayer` não tem como ser parado de fora.
fn stop_all_sounds() {
    #[cfg(not(windows))]
    {
        // Só os do usuário atual (o dono de `/proc/self`): nunca os tocadores de outras contas.
        let uid = match std::fs::metadata("/proc/self") {
            Ok(meta) => std::os::unix::fs::MetadataExt::uid(&meta).to_string(),
            Err(e) => {
                log::error!("parar sons: {e}");
                return;
            }
        };
        for player in SOUND_PLAYERS {
            let mut cmd = std::process::Command::new("pkill");
            if let Err(e) = spawn_detached(cmd.args(["-x", "-U", &uid, player])) {
                log::error!("parar sons ({player}): {e}");
            }
        }
    }
}

/// Maior linha de comando aceita (a config é editável à mão; um limite evita surpresas).
pub const MAX_COMMAND_CHARS: usize = 4_000;

/// Roda a linha no shell do sistema sem esperar terminar (um comando longo não trava as teclas).
fn run_command(command: &str) -> Result<(), String> {
    let command = command.trim();
    if command.is_empty() {
        return Err("comando vazio".into());
    }
    if command.chars().count() > MAX_COMMAND_CHARS {
        return Err(format!("comando maior que {MAX_COMMAND_CHARS} caracteres"));
    }
    #[cfg(windows)]
    let mut cmd = {
        let mut cmd = std::process::Command::new("cmd");
        cmd.args(["/C", command]);
        cmd
    };
    #[cfg(not(windows))]
    let mut cmd = {
        let mut cmd = std::process::Command::new("sh");
        cmd.args(["-c", command]);
        cmd
    };
    spawn_detached(hide_console(&mut cmd))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Roda código bloqueante (teclado) fora das threads async e registra o erro, se houver.
async fn run_blocking(
    what: &'static str,
    job: impl FnOnce() -> Result<(), String> + Send + 'static,
) {
    match tokio::task::spawn_blocking(job).await {
        Ok(Err(e)) => log::error!("{what}: {e}"),
        Ok(Ok(())) => {}
        Err(e) => log::error!("{what}: {e}"),
    }
}

fn type_text(text: &str) -> Result<(), String> {
    if text.chars().count() > MAX_TYPE_CHARS {
        return Err(format!("texto maior que {MAX_TYPE_CHARS} caracteres"));
    }
    with_enigo(|e| e.text(text).map_err(|e| e.to_string()))
}

/// Um só Enigo para o serviço inteiro. No Wayland cada `Enigo::new` registra um teclado virtual
/// novo, e o compositor só aplica o keymap dele depois de um vaivém: as primeiras teclas podiam se
/// perder. Se uma ação falhar, a instância é descartada e a próxima cria outra (conexão caída).
static ENIGO: std::sync::Mutex<Option<Enigo>> = std::sync::Mutex::new(None);

fn with_enigo(job: impl FnOnce(&mut Enigo) -> Result<(), String>) -> Result<(), String> {
    let mut slot = crate::sync::lock(&ENIGO);
    let enigo = match slot.take() {
        Some(enigo) => enigo,
        None => new_enigo().map_err(|e| e.to_string())?,
    };
    let result = job(slot.insert(enigo));
    if result.is_err() {
        *slot = None;
    }
    result
}

#[cfg(windows)]
fn new_enigo() -> Result<Enigo, enigo::NewConError> {
    Enigo::new(&Settings::default())
}

/// No Wayland o enigo abre também o X11 e manda cada tecla pelos dois: um app do XWayland recebia
/// algumas em dobro (um "mudo" que liga e desliga). Com o teclado virtual do Wayland no ar, o X11
/// fica de fora; ele é a reserva de onde esse teclado não existe (GNOME, KDE e sessões X11).
#[cfg(not(windows))]
fn new_enigo() -> Result<Enigo, enigo::NewConError> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
        let wayland_only = Settings {
            // Nome que não é um display: a conexão X11 falha na hora.
            x11_display: Some("nenhum".into()),
            ..Settings::default()
        };
        if let Ok(enigo) = Enigo::new(&wayland_only) {
            return Ok(enigo);
        }
    }
    Enigo::new(&Settings::default())
}

/// Só métodos usuais; qualquer outro texto é recusado em vez de virar GET sem aviso.
pub const WEBHOOK_METHODS: [&str; 6] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"];

fn webhook_method(name: &str) -> Option<reqwest::Method> {
    match name.trim().to_uppercase().as_str() {
        "GET" => Some(reqwest::Method::GET),
        "POST" => Some(reqwest::Method::POST),
        "PUT" => Some(reqwest::Method::PUT),
        "PATCH" => Some(reqwest::Method::PATCH),
        "DELETE" => Some(reqwest::Method::DELETE),
        "HEAD" => Some(reqwest::Method::HEAD),
        _ => None,
    }
}

/// URL sem credenciais, query e fragmento: tokens costumam ir nesses campos e o log é texto puro.
fn loggable_url(url: &str) -> String {
    match reqwest::Url::parse(url) {
        Ok(u) => format!(
            "{}://{}{}",
            u.scheme(),
            u.host_str().unwrap_or("?"),
            u.path()
        ),
        Err(_) => "<url inválida>".to_string(),
    }
}

fn parse_key(s: &str) -> Option<Key> {
    let l = s.to_lowercase();
    Some(match l.as_str() {
        "ctrl" | "control" => Key::Control,
        "shift" => Key::Shift,
        "alt" => Key::Alt,
        "meta" | "win" | "super" => Key::Meta,
        "enter" => Key::Return,
        "esc" | "escape" => Key::Escape,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "print" | "printscreen" | "prtsc" => Key::PrintScr,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        "f13" => Key::F13,
        "f14" => Key::F14,
        "f15" => Key::F15,
        "f16" => Key::F16,
        "f17" => Key::F17,
        "f18" => Key::F18,
        "f19" => Key::F19,
        "f20" => Key::F20,
        "f21" => Key::F21,
        "f22" => Key::F22,
        "f23" => Key::F23,
        "f24" => Key::F24,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "insert" => Key::Insert,
        "playpause" => Key::MediaPlayPause,
        "next" => Key::MediaNextTrack,
        "prev" => Key::MediaPrevTrack,
        "volup" => Key::VolumeUp,
        "voldown" => Key::VolumeDown,
        "mute" => Key::VolumeMute,
        _ => {
            let mut c = l.chars();
            match (c.next(), c.next()) {
                (Some(ch), None) => Key::Unicode(ch),
                _ => return None,
            }
        }
    })
}

pub fn is_valid_key(name: &str) -> bool {
    parse_key(name).is_some()
}

fn hotkey(keys: &[String]) -> Result<(), String> {
    let parsed: Vec<Key> = keys
        .iter()
        .map(|k| parse_key(k).ok_or(format!("tecla inválida: {k}")))
        .collect::<Result<_, _>>()?;
    #[cfg(not(windows))]
    let strokes = strokes(&parsed);
    #[cfg(windows)]
    let strokes: Vec<Stroke> = parsed.into_iter().map(Stroke::Key).collect();
    with_enigo(|e| {
        press_chord(&strokes, |stroke, direction| {
            match stroke {
                Stroke::Key(key) => e.key(key, direction),
                #[cfg(not(windows))]
                Stroke::Code(code) => e.raw(code, direction),
            }
            .map_err(|e| e.to_string())
        })
    })
}

/// Uma tecla a apertar: pelo nome ou pela posição no teclado.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stroke {
    Key(Key),
    #[cfg(not(windows))]
    Code(u16),
}

/// Código xkb (evdev + 8) da tecla "1" da fileira de números; as outras vêm em seguida, até o "0".
#[cfg(not(windows))]
const DIGIT_ROW: u16 = 10;

/// Símbolos e o que cada um vira com Shift (US; o que muda no ABNT2 são os números, que vão por
/// posição).
#[cfg(not(windows))]
const SHIFTED: [(char, char); 11] = [
    ('-', '_'),
    ('=', '+'),
    ('[', '{'),
    (']', '}'),
    ('\\', '|'),
    (';', ':'),
    ('\'', '"'),
    (',', '<'),
    ('.', '>'),
    ('/', '?'),
    ('`', '~'),
];

/// As teclas de um atalho como o enigo precisa delas no Linux. No Wayland ele procura o caractere
/// no estado atual do teclado: com o Shift apertado, "m" não existe (existe "M"), e ele troca o mapa
/// do teclado no meio do atalho, o que solta o Ctrl e o Shift. Por isso, depois do Shift, a letra
/// vai maiúscula, o símbolo vai na forma com Shift e o número vai pela posição da tecla.
#[cfg(not(windows))]
fn strokes(keys: &[Key]) -> Vec<Stroke> {
    let mut shift = false;
    keys.iter()
        .map(|key| {
            shift |= *key == Key::Shift;
            match *key {
                Key::Unicode(c) if shift => with_shift(c),
                key => Stroke::Key(key),
            }
        })
        .collect()
}

#[cfg(not(windows))]
fn with_shift(c: char) -> Stroke {
    if let Some(digit) = c.to_digit(10) {
        // A fileira começa no 1 e termina no 0.
        return Stroke::Code(DIGIT_ROW + (digit as u16 + 9) % 10);
    }
    let shifted = SHIFTED.iter().find(|(plain, _)| *plain == c);
    let upper = || c.to_uppercase().next().unwrap_or(c);
    Stroke::Key(Key::Unicode(shifted.map_or_else(upper, |(_, s)| *s)))
}

/// Aperta as teclas em ordem e solta em ordem inversa. Se um aperto falhar, solta as já apertadas
/// antes de devolver o erro (senão Ctrl/Win ficariam presos no sistema); a soltura tenta todas.
fn press_chord<K: Copy>(
    keys: &[K],
    mut send: impl FnMut(K, Direction) -> Result<(), String>,
) -> Result<(), String> {
    for (i, key) in keys.iter().enumerate() {
        if let Err(e) = send(*key, Direction::Press) {
            for held in keys[..i].iter().rev() {
                let _ = send(*held, Direction::Release);
            }
            return Err(e);
        }
    }
    let mut first_error = None;
    for key in keys.iter().rev() {
        if let Err(e) = send(*key, Direction::Release) {
            first_error.get_or_insert(e);
        }
    }
    first_error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_and_rejects_unknown_keys() {
        assert!(parse_key("Ctrl").is_some());
        assert!(parse_key("a").is_some());
        assert!(parse_key("playpause").is_some());
        assert!(parse_key("naoexiste").is_none());
        for name in ["f13", "f24", "home", "end", "pageup", "pagedown", "insert"] {
            assert!(parse_key(name).is_some(), "{name}");
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn after_shift_the_key_goes_in_its_shifted_form() {
        let sent = |names: &[&str]| {
            let keys: Vec<Key> = names.iter().map(|n| parse_key(n).unwrap()).collect();
            *strokes(&keys).last().unwrap()
        };
        assert_eq!(
            sent(&["ctrl", "shift", "m"]),
            Stroke::Key(Key::Unicode('M'))
        );
        assert_eq!(sent(&["shift", "/"]), Stroke::Key(Key::Unicode('?')));
        assert_eq!(sent(&["meta", "shift", "1"]), Stroke::Code(10));
        assert_eq!(sent(&["meta", "shift", "0"]), Stroke::Code(19));
        // Sem Shift, e nas teclas com nome, nada muda.
        assert_eq!(sent(&["ctrl", "m"]), Stroke::Key(Key::Unicode('m')));
        assert_eq!(sent(&["shift", "f5"]), Stroke::Key(Key::F5));
    }

    #[test]
    fn a_failed_press_releases_the_keys_already_held() {
        let mut log = Vec::new();
        let result = press_chord(&[Key::Control, Key::Shift, Key::Unicode('s')], |k, d| {
            log.push((k, d));
            if matches!((k, d), (Key::Unicode('s'), Direction::Press)) {
                Err("falhou".to_string())
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err("falhou".to_string()));
        assert_eq!(
            log,
            vec![
                (Key::Control, Direction::Press),
                (Key::Shift, Direction::Press),
                (Key::Unicode('s'), Direction::Press),
                (Key::Shift, Direction::Release),
                (Key::Control, Direction::Release),
            ]
        );
    }

    #[test]
    fn a_failed_release_still_releases_every_key() {
        let mut releases = 0;
        let result = press_chord(&[Key::Control, Key::Unicode('c')], |_, d| {
            if d == Direction::Release {
                releases += 1;
                return Err("solta".to_string());
            }
            Ok(())
        });
        assert_eq!(result, Err("solta".to_string()));
        assert_eq!(releases, 2);
    }

    #[tokio::test]
    async fn multi_action_runs_steps_in_order_and_waits_on_delay() {
        let exec = Executor::new(tokio::runtime::Handle::current());
        let started = std::time::Instant::now();
        exec.run_step(
            ButtonAction::MultiAction {
                steps: vec![
                    ButtonAction::Delay { ms: 150 },
                    ButtonAction::TypeText {
                        text: "x".repeat(MAX_TYPE_CHARS + 1),
                    },
                    ButtonAction::NextPage,
                ],
            },
            &SoundBanks::new(),
        )
        .await;
        assert!(started.elapsed() >= std::time::Duration::from_millis(150));
    }

    #[test]
    fn a_missing_sound_file_is_refused_before_calling_a_player() {
        let err = play_sound("/nao/existe/aplausos.ogg", None).unwrap_err();
        assert!(err.contains("não encontrado"), "{err}");
        assert!(play_sound("  ", Some(0.5)).is_err());
    }

    #[cfg(not(windows))]
    #[test]
    fn each_player_gets_volume_in_its_own_scale() {
        assert_eq!(volume_arg("pw-play", 0.5), "--volume=0.500");
        assert_eq!(volume_arg("paplay", 0.5), "--volume=32768");
        assert_eq!(volume_arg("paplay", 1.0), "--volume=65536");
    }

    #[test]
    fn an_empty_or_huge_command_is_refused() {
        assert!(run_command("   ").is_err());
        assert!(run_command(&"x".repeat(MAX_COMMAND_CHARS + 1)).is_err());
    }

    #[test]
    fn type_text_refuses_oversized_text() {
        let err = type_text(&"a".repeat(MAX_TYPE_CHARS + 1)).unwrap_err();
        assert!(err.contains("maior"), "{err}");
    }

    #[test]
    fn webhook_method_accepts_known_and_rejects_the_rest() {
        assert_eq!(webhook_method(" post "), Some(reqwest::Method::POST));
        assert_eq!(webhook_method("delete"), Some(reqwest::Method::DELETE));
        assert_eq!(webhook_method(""), None);
        assert_eq!(webhook_method("DELET"), None);
    }

    #[test]
    fn loggable_url_drops_credentials_query_and_fragment() {
        assert_eq!(
            loggable_url("https://user:pw@host.io:8443/a/b?token=x#f"),
            "https://host.io/a/b"
        );
        assert_eq!(loggable_url("não é url"), "<url inválida>");
    }

    async fn wait_for(cond: impl Fn() -> bool) -> bool {
        for _ in 0..50 {
            if cond() {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        false
    }

    #[tokio::test]
    async fn webhook_sends_method_and_body() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/hook", listener.local_addr().unwrap());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 2048];
            let n = s.read(&mut buf).unwrap();
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
            tx.send(String::from_utf8_lossy(&buf[..n]).into_owned())
                .unwrap();
        });
        let exec = Executor::new(tokio::runtime::Handle::current());
        exec.run(
            ButtonAction::HttpWebhook {
                url,
                method: "post".into(),
                body: Some("ping".into()),
            },
            &AppConfig::default(),
        );
        let req = tokio::task::spawn_blocking(move || {
            rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()
        })
        .await
        .unwrap();
        assert!(req.starts_with("POST /hook"), "{req}");
        assert!(req.ends_with("ping"), "{req}");
    }

    #[tokio::test]
    async fn launch_app_runs_process_with_args() {
        let out = std::env::temp_dir().join(format!("akp_launch_{}.txt", std::process::id()));
        let exec = Executor::new(tokio::runtime::Handle::current());
        #[cfg(windows)]
        let (program, flags) = ("cmd", ["/C", "echo", "ok", ">"]);
        #[cfg(not(windows))]
        let (program, flags) = ("sh", ["-c", "echo ok >\"$0\"", ""]);
        // No Linux o caminho vai como `$0` do `sh -c`; no Windows, depois do `>`.
        let mut args: Vec<String> = flags.map(String::from).into_iter().collect();
        #[cfg(windows)]
        args.push(out.display().to_string());
        #[cfg(not(windows))]
        {
            args.pop();
            args.push(out.display().to_string());
        }
        exec.run(
            ButtonAction::LaunchApp {
                path: program.into(),
                args,
            },
            &AppConfig::default(),
        );
        let probe = out.clone();
        assert!(wait_for(move || probe.exists()).await);
        let _ = std::fs::remove_file(out);
    }
}
