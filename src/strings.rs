//! Textos da interface em português (idioma do código) e inglês. O texto em português é a própria
//! chave: `t("Salvo")` devolve o original no idioma padrão, ou a tradução se existir; o que ainda
//! não foi traduzido continua em português em vez de quebrar.
use crate::config::schema::Language;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static LANGUAGE: AtomicU8 = AtomicU8::new(0);

/// Define o idioma da interface (chamado quando a preferência muda).
pub fn set_language(lang: Language) {
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
}

/// Idioma atual da interface.
pub fn language() -> Language {
    if english() {
        Language::En
    } else {
        Language::Pt
    }
}

fn english() -> bool {
    LANGUAGE.load(Ordering::Relaxed) == Language::En as u8
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static TABLE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    TABLE.get_or_init(|| EN.iter().copied().collect())
}

/// Para testes de textos que chegam a `t` por variável (o verificador de fontes não os vê).
#[cfg(test)]
pub(crate) fn has_translation(pt: &str) -> bool {
    table().contains_key(pt)
}

/// Texto no idioma atual. `pt` é o texto original, em português.
pub fn t(pt: &str) -> &str {
    if !english() {
        return pt;
    }
    table().get(pt).copied().unwrap_or(pt)
}

/// Nome de página ou perfil para exibir. Os nomes que o próprio programa cria ("Default", "Page 1",
/// "Página 2", "Perfil 3") aparecem no idioma atual; o que o usuário escreveu passa intacto.
/// Só muda a exibição: o nome guardado na config não é alterado.
pub fn display_name(name: &str) -> String {
    localize_name(name, english())
}

fn localize_name(name: &str, english: bool) -> String {
    if name == "Default" || name == "Padrão" {
        return if english { "Default" } else { "Padrão" }.to_string();
    }
    let numbered = [
        ("Page ", "Página "),
        ("Página ", "Página "),
        ("Profile ", "Perfil "),
        ("Perfil ", "Perfil "),
    ];
    for (prefix, pt) in numbered {
        let Some(n) = name.strip_prefix(prefix) else {
            continue;
        };
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let word = match (pt.trim_end(), english) {
            ("Página", true) => "Page ",
            ("Perfil", true) => "Profile ",
            _ => pt,
        };
        return format!("{word}{n}");
    }
    name.to_string()
}

/// Como `t`, mas preenche cada `{}` do modelo, em ordem, com os argumentos.
pub fn tf(pt: &str, args: &[&dyn Display]) -> String {
    let mut out = String::new();
    let mut rest = t(pt);
    for arg in args {
        match rest.split_once("{}") {
            Some((head, tail)) => {
                out.push_str(head);
                out.push_str(&arg.to_string());
                rest = tail;
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

/// Traduções para inglês: (português, inglês).
const EN: &[(&str, &str)] = &[
    ("(escolha)", "(choose)"),
    ("(vazio)", "(empty)"),
    ("Abrir editor", "Open editor"),
    ("Abrir pasta de logs", "Open logs folder"),
    ("Abrir site", "Open website"),
    (
        "Ajuste texto, cor e ícone no painel à direita",
        "Adjust text, color and icon in the panel on the right",
    ),
    ("Alternar", "Toggle"),
    ("Alternar entre dois estados", "Toggle between two states"),
    ("Anterior", "Previous"),
    ("Ao segurar (opcional)", "On hold (optional)"),
    ("Ao tocar", "On press"),
    ("Aparelho conectado.", "Device connected."),
    ("Aparelho desconectado", "Device disconnected"),
    ("Aparelho desconectado.", "Device disconnected."),
    ("Serviço parado.", "Service stopped."),
    (
        "Ele é quem fala com o aparelho; sem ele as teclas não respondem.",
        "It is what talks to the device; without it the keys do nothing.",
    ),
    ("Iniciar serviço", "Start service"),
    ("SERVIÇO PARADO", "SERVICE STOPPED"),
    (
        "O serviço em segundo plano não está rodando.",
        "The background service is not running.",
    ),
    (
        "Aparelho não encontrado. Confira o cabo USB.",
        "Device not found. Check the USB cable.",
    ),
    ("Aparência", "Appearance"),
    (
        "Aplica no aparelho ao salvar.",
        "Applies to the device when saved.",
    ),
    ("Aplicativo", "Application"),
    ("Aplicativo...", "Application..."),
    ("Aplicativos", "Applications"),
    ("App", "App"),
    ("Apps instalados", "Installed apps"),
    ("Argumentos", "Arguments"),
    ("Arraste uma ação", "Drag an action"),
    ("Atalho", "Shortcut"),
    ("Atalhos", "Shortcuts"),
    ("Ativar ação ao segurar", "Enable action on hold"),
    ("Ação", "Action"),
    ("Ação personalizada", "Custom action"),
    ("TECLA {}", "KEY {}"),
    ("Bloco de notas", "Notepad"),
    ("Bloquear", "Lock"),
    ("Brilho do aparelho", "Device brightness"),
    ("Buscar app", "Search apps"),
    ("Buscar ação", "Search actions"),
    ("COMECE POR AQUI", "START HERE"),
    ("CONECTADO", "CONNECTED"),
    ("Cada toque troca a aparência", "Each press swaps the look"),
    ("Calculadora", "Calculator"),
    ("Captura", "Screenshot"),
    ("Claro", "Light"),
    ("Clique numa tecla do aparelho", "Click a key on the device"),
    (
        "Clique para editar · arraste uma ação da bandeja · arraste entre teclas para trocar",
        "Click to edit · drag an action from the tray · drag between keys to swap",
    ),
    ("Colado na tecla {}", "Pasted on key {}"),
    ("Colar", "Paste"),
    ("Copiar", "Copy"),
    ("Cor de destaque", "Accent color"),
    ("Cor do botão", "Button color"),
    ("Corpo da requisição", "Request body"),
    ("Ctrl+Shift+Z", "Ctrl+Shift+Z"),
    ("Ctrl+Z", "Ctrl+Z"),
    ("DESCONECTADO", "DISCONNECTED"),
    ("Desfazer", "Undo"),
    ("Diagnóstico", "Diagnostics"),
    ("Digitar (ex: meta+d)", "Type (e.g. meta+d)"),
    (
        "Duplo clique renomeia · clique direito abre o menu",
        "Double-click to rename · right-click for the menu",
    ),
    (
        "Escolha uma ação na bandeja abaixo, ou arraste-a até a tecla",
        "Pick an action in the tray below, or drag it onto the key",
    ),
    (
        "Escolha uma ação em Ações ou dê um nome em Aparência.",
        "Pick an action in Actions, or give it a name in Appearance.",
    ),
    (
        "Escolha uma ação em Ações, ou arraste-a até a tecla",
        "Pick an action in Actions, or drag it onto the key",
    ),
    ("Escolher", "Choose"),
    ("Escolher app instalado", "Choose installed app"),
    ("Escuro", "Dark"),
    ("Estado da conexão", "Connection status"),
    ("Esvazia este botão (Del)", "Empties this button (Del)"),
    ("Executa a ação agora", "Runs the action now"),
    ("Ações", "Actions"),
    ("+ Ação personalizada", "+ Custom action"),
    ("Outras", "Other"),
    (
        "Clique para aplicar ou arraste até uma tecla",
        "Click to apply or drag onto a key",
    ),
    ("+ Tecla {}", "+ Key {}"),
    ("limpar", "clear"),
    ("copiar", "copy"),
    ("colar", "paste"),
    ("trocar teclas", "swap keys"),
    ("Arraste", "Drag"),
    ("Refazer (Ctrl+Shift+Z)", "Redo (Ctrl+Shift+Z)"),
    ("Desfazer (Ctrl+Z)", "Undo (Ctrl+Z)"),
    ("Limpar tecla (Del)", "Clear key (Del)"),
    ("Colar (Ctrl+V)", "Paste (Ctrl+V)"),
    ("Copiar (Ctrl+C)", "Copy (Ctrl+C)"),
    ("Atalho vazio", "Empty shortcut"),
    ("Abre um programa", "Opens a program"),
    ("Chama uma URL", "Calls a URL"),
    ("Troca de página", "Switches page"),
    ("Troca de perfil", "Switches profile"),
    ("Abre o mixer de volume", "Opens the volume mixer"),
    ("Digita: {}", "Types: {}"),
    ("Digita um texto", "Types a text"),
    ("Espera {} ms", "Waits {} ms"),
    ("Multi-ação sem passos", "Multi-action with no steps"),
    ("Multi-ação: {} passos", "Multi-action: {} steps"),
    ("Vai para a próxima página", "Goes to the next page"),
    ("Volta à página anterior", "Goes back one page"),
    ("Multi", "Multi"),
    ("Pág. +", "Page +"),
    ("Pág. −", "Page −"),
    ("Pausa", "Pause"),
    ("Texto a digitar", "Text to type"),
    ("Passos (em ordem)", "Steps (in order)"),
    ("Adicionar passo", "Add step"),
    ("Subir passo", "Move step up"),
    ("Descer passo", "Move step down"),
    ("Remover passo", "Remove step"),
    ("Pausa (ms)", "Pause (ms)"),
    ("Editar", "Edit"),
    ("Iniciar com o sistema", "Start with the system"),
    ("Omarchy", "Omarchy"),
    (
        "A cor de destaque segue o tema do Omarchy",
        "The accent color follows the Omarchy theme",
    ),
    ("Atalho: {}", "Shortcut: {}"),
    ("Abre: {}", "Opens: {}"),
    ("Web: {} {}", "Web: {} {}"),
    ("Mídia: {}", "Media: {}"),
    ("Vai para a página {}", "Goes to page {}"),
    ("Vai para o perfil {}", "Goes to profile {}"),
    ("Esta tecla ainda não tem ação", "This key has no action yet"),
    (
        "Atalho vazio: grave ou digite as teclas",
        "Empty shortcut: record or type the keys",
    ),
    ("O atalho tem uma tecla desconhecida", "The shortcut has an unknown key"),
    ("Escolha o programa que a tecla abre", "Choose the program this key opens"),
    (
        "A URL precisa começar com http:// ou https://",
        "The URL must start with http:// or https://",
    ),
    ("Escolha a página de destino", "Choose the target page"),
    ("Escolha o perfil de destino", "Choose the target profile"),
    (
        "Escolha a ação ao segurar, ou desative-a",
        "Choose the hold action, or turn it off",
    ),
    ("Excluir perfil", "Delete profile"),
    ("Excluir página", "Delete page"),
    ("Explorador", "Explorer"),
    ("Falha ao salvar", "Save failed"),
    ("Fundo", "Background"),
    ("Idioma", "Language"),
    ("Imagem (PNG ou JPG)", "Image (PNG or JPG)"),
    ("Imagem (PNG, JPG)", "Image (PNG, JPG)"),
    ("Inicialização", "Startup"),
    ("Iniciar com o Windows", "Start with Windows"),
    ("Ligado:", "On:"),
    ("Limpar", "Clear"),
    ("Limpar atalho", "Clear shortcut"),
    ("Limpar botão", "Clear button"),
    ("Limpar imagem", "Clear image"),
    ("Mover para a direita", "Move right"),
    ("Mover para a esquerda", "Move left"),
    ("Mudo", "Mute"),
    ("Método", "Method"),
    ("Mídia", "Media"),
    ("Nada encontrado para “{}”.", "Nothing found for “{}”."),
    ("Navegação", "Navigation"),
    (
        "Nenhum programa encontrado. Use “Procurar .exe”.",
        "No programs found. Use “Browse .exe”.",
    ),
    (
        "Nenhum programa encontrado. Use “Procurar programa”.",
        "No programs found. Use “Browse program”.",
    ),
    ("Nenhuma", "None"),
    (
        "Nenhuma ação encontrada para “{}”. Limpe a busca para ver todas.",
        "No action found for “{}”. Clear the search to see them all.",
    ),
    ("Mostra no aparelho os apps com som: ícone com a porcentagem em cima, + no meio e − embaixo. Esta tecla vira SAIR (segure para sair se houver mais de 5 apps).",
        "Shows the apps playing sound on the device: icon with the percentage on top, + in the middle and − below. This key becomes EXIT (hold it to exit when there are more than 5 apps).",
    ),
    ("MAIS", "MORE"),
    ("SAIR", "EXIT"),
    ("SEGURE: SAIR", "HOLD: EXIT"),
    ("Mixer", "Mixer"),
    ("Nome do perfil", "Profile name"),
    ("Nova página", "New page"),
    ("Nova tentativa em instantes.", "Retrying shortly."),
    ("Novo nome da página", "New page name"),
    ("Novo perfil", "New profile"),
    ("Outra", "Other"),
    ("Pasta", "Folder"),
    ("Perfil", "Profile"),
    ("Perfil de destino", "Target profile"),
    ("Perfil excluído", "Profile deleted"),
    ("Perfil {}", "Profile {}"),
    ("Personalizada", "Custom"),
    ("Play", "Play"),
    ("Play/Pause", "Play/Pause"),
    ("Preferências", "Preferences"),
    (
        "Procurando programas instalados…",
        "Looking for installed programs…",
    ),
    ("Procurar .exe", "Browse .exe"),
    ("Procurar programa", "Browse program"),
    ("Texto na tecla (ex.: Mudo). Enter quebra a linha", "Key text (e.g. Mute). Enter breaks the line"),
    ("Topo", "Top"),
    ("Tela lateral", "Side screen"),
    ("Página {} pronta · Ctrl+Z desfaz", "{} page ready · Ctrl+Z undoes"),
    ("Trabalho", "Work"),
    ("Streaming", "Streaming"),
    ("Ou comece com uma página pronta:", "Or start with a ready page:"),
    ("Comece por aqui", "Start here"),
    ("Abrir esta página", "Open this page"),
    ("Pasta criada. \"Abrir esta página\" (ou duplo clique na tecla) entra nela para montar as teclas.", "Folder created. \"Open this page\" (or double-click the key) goes into it to set up its keys."),
    ("Pasta: {}", "Folder: {}"),
    ("Voltar", "Back"),
    ("Pasta {}", "Folder {}"),
    ("GRAVANDO", "RECORDING"),
    ("AO VIVO", "LIVE"),
    ("Mic mudo", "Mic mute"),
    ("MIC MUDO", "MIC MUTED"),
    ("Muda sozinha: a música enquanto toca; sem música, ou em pausa há mais de um minuto e meio, o relógio. No ar, gravando ou com o microfone mudo, um aviso vermelho aparece no alto.", "Switches on its own: the song while it plays; with no music, or paused for more than a minute and a half, the clock. When live, recording or with the microphone muted, a red notice shows at the top."),
    ("Nada tocando", "Nothing playing"),
    ("Tocando agora", "Now playing"),
    ("Ctrl Z", "Ctrl Z"),
    ("andar entre as teclas", "move between keys"),
    ("Setas", "Arrows"),
    ("desfazer", "undo"),
    ("Atalhos do teclado", "Keyboard shortcuts"),
    ("Organizar cores", "Arrange colors"),
    ("Recentes", "Recent"),
    ("Edição", "Editing"),
    ("Trocar app…", "Change app…"),
    ("Escolher app…", "Choose app…"),
    ("Ex.: meta+d, ctrl+shift+m", "E.g.: meta+d, ctrl+shift+m"),
    ("Digitar o atalho", "Type the shortcut"),
    ("Avançado", "Advanced"),
    ("Nenhum programa escolhido", "No program chosen"),
    ("Sem isso, os dois toques fazem a ação de \"Ao tocar\".", "Without it, both taps run the \"On tap\" action."),
    ("sem ação", "no action"),
    ("ligado", "on"),
    ("desligado", "off"),
    ("Fazer outra ação ao segurar", "Do another action when held"),
    ("Ao segurar", "When held"),
    ("Limpar tecla", "Clear key"),
    ("Mais ações da tecla", "More key actions"),
    ("Tecla {}", "Key {}"),
    ("Escolha um app", "Choose an app"),
    ("Muda no aparelho enquanto você arrasta.", "Changes on the device while you drag."),
    ("Problemas com o aparelho", "Device problems"),
    ("Keyforge {}", "Keyforge {}"),
    ("Versão", "Version"),
    ("Fechar", "Close"),
    ("Sobre", "About"),
    ("Integrações", "Integrations"),
    ("Geral", "General"),
    ("Estado do aparelho", "Device status"),
    ("Gerenciar", "Manage"),
    ("No aparelho", "On the device"),
    ("Enviando…", "Sending…"),
    ("Desconectado", "Disconnected"),
    ("Serviço parado", "Service stopped"),
    ("Site", "Website"),
    ("Endereço do site", "Website address"),
    ("Comece com https:// (ou http://).", "Start with https:// (or http://)."),
    ("Abre o site {}", "Opens {}"),
    ("Abre um site", "Opens a website"),
    ("Testar aparelho", "Test device"),
    ("O aparelho pede cada tecla, uma pressão longa e duas respostas SIM/NÃO. Nenhuma ação roda; ao fim, a página volta e o resultado fica em selftest.txt, na pasta da config.", "The device asks for each key, a long press and two YES/NO answers. No action runs; at the end the page comes back and the result is saved to selftest.txt in the config folder."),
    ("Autoteste no aparelho: aperte a tecla azul de cada vez.", "Device self-test: press the blue key each time."),
    ("Autoteste: o aparelho não está conectado.", "Self-test: the device is not connected."),
    ("Autoteste já em andamento no aparelho.", "Self-test already running on the device."),
    ("Autoteste: este aparelho tem teclas de menos para as respostas SIM/NÃO.", "Self-test: this device has too few keys for the YES/NO answers."),
    ("Autoteste: o serviço não entendeu o pedido (versão antiga?).", "Self-test: the service did not understand the request (old version?)."),
    ("Autoteste: o serviço em segundo plano não está rodando.", "Self-test: the background service is not running."),
    ("{}\nAPERTE", "{}\nPRESS"),
    ("ERRO", "FAIL"),
    ("FIM\nTUDO OK", "DONE\nALL OK"),
    ("FIM\n{} falha(s)", "DONE\n{} failure(s)"),
    ("Teste\n{} de {}", "Test\n{} of {}"),
    ("Segure a\ntecla 1", "Hold\nkey 1"),
    ("SEGURE\n1 s", "HOLD\n1 s"),
    ("SIM", "YES"),
    ("NÃO", "NO"),
    ("Ficou\nescuro?", "Got\ndarker?"),
    ("Lateral\n3 cores?", "Side\n3 colors?"),
    ("Experimental", "Experimental"),
    ("Este modelo ainda não foi provado num aparelho de verdade: teclas trocadas ou tela apagada podem acontecer.", "This model has not been proven on a real device yet: swapped keys or a blank screen may happen."),
    ("Tela lateral: clique para escolher o que ela mostra nesta página", "Side screen: click to choose what it shows on this page"),
    ("Tela lateral · {}", "Side screen · {}"),
    ("Mostrar", "Show"),
    ("Nada", "Nothing"),
    ("Nome da página", "Page name"),
    ("Trocar", "Change"),
    ("Tipo de ação: {}. Trocar", "Action type: {}. Change"),
    ("Trocar o tipo apaga os campos desta ação.", "Changing the type clears this action's fields."),
    ("Recortada para preencher {} x {} px (em pé).", "Cropped to fill {} x {} px (portrait)."),
    ("Cada página tem a sua. Experimental: o desenho da faixa foi medido num AKP153E 0300:3010 por outro projeto; se aparecer cortado ou fora do lugar, avise.", "Each page has its own. Experimental: the strip layout was measured on an AKP153E 0300:3010 by another project; if it looks cut off or misplaced, let us know."),
    ("Som", "Sound"),
    ("Tocar som", "Play sound"),
    ("Arquivo de som", "Sound file"),
    ("Nenhum", "None"),
    ("Arquivo WAV. Tocado sem esperar: a tecla responde na hora.", "WAV file. Played without waiting: the key responds at once."),
    ("WAV, OGG, FLAC ou MP3, pelo pw-play (ou paplay). Tocado sem esperar.", "WAV, OGG, FLAC or MP3, through pw-play (or paplay). Played without waiting."),
    ("Toca: {}", "Plays: {}"),
    ("Toca um som", "Plays a sound"),
    ("Escolha o arquivo de som", "Choose the sound file"),
    ("Esta tecla só mostra informação; não há o que testar", "This key only shows information; there is nothing to test"),
    ("Monitor", "Monitor"),
    ("MUDO", "MUTED"),
    ("Embelezar página", "Beautify page"),
    ("Cor da categoria, fundo em degradê, rótulo e ícone nas teclas que não têm. Ctrl+Z desfaz.", "Category color, gradient background, and a label and icon on keys that lack them. Ctrl+Z undoes."),
    ("A página já está embelezada", "The page is already beautified"),
    ("{} teclas embelezadas", "{} keys beautified"),
    ("Fundo em degradê", "Gradient background"),
    ("Mostrar rótulo", "Show label"),
    ("Tocando", "Playing"),
    ("Monitor: {}", "Monitor: {}"),
    ("Sistema", "System"),
    ("Temperatura", "Temperature"),
    ("Atualiza a cada 2 segundos. No Windows não há leitura de temperatura: aparece \"--\".", "Updates every 2 seconds. Windows has no temperature reading: it shows \"--\"."),
    ("Atualiza a cada 2 segundos. Barra verde, âmbar acima de 60% e vermelha acima de 85%.", "Updates every 2 seconds. Green bar, amber above 60% and red above 85%."),
    ("Dois estados", "Two states"),
    ("Cada toque alterna entre normal e ligado", "Each press switches between normal and on"),
    ("Ex.: microfone ligado/desligado, live no ar/fora do ar. Teclas do OBS já acendem sozinhas com o estado do OBS.", "E.g. mic on/off, stream live/offline. OBS keys already light up by themselves with the OBS state."),
    ("Mostrar o estado ligado na prévia", "Show the on state in the preview"),
    ("Rótulo ligado", "Label when on"),
    ("Segundo toque", "Second press"),
    ("Fazer outra ação ao desligar", "Do another action when switching off"),
    ("Sem isso, os dois toques fazem a ação da aba Ação.", "Without it, both presses run the action from the Action tab."),
    ("Apagar a tela sem uso", "Turn the screen off when idle"),
    ("Nunca", "Never"),
    ("Após {} min", "After {} min"),
    ("O primeiro toque só acende a tela, sem disparar a tecla.", "The first press only wakes the screen, without triggering the key."),
    ("Trocar cena", "Switch scene"),
    ("Transmitir", "Stream"),
    ("Gravar", "Record"),
    ("Pausar gravação", "Pause recording"),
    ("Câmera virtual", "Virtual camera"),
    ("Buffer de replay", "Replay buffer"),
    ("Salvar replay", "Save replay"),
    ("No OBS", "In OBS"),
    ("Cena", "Scene"),
    ("Entrada de áudio", "Audio input"),
    ("Escolha a cena", "Choose the scene"),
    ("Escolha a entrada", "Choose the input"),
    ("ou digite o nome exato", "or type the exact name"),
    ("Ligada (gravando, no ar, na cena, mudo), a tecla fica vermelha ou acesa; o segundo estado em Alternar substitui esse destaque.", "When on (recording, live, in the scene, muted) the key turns red or lights up; a second state in Toggle replaces that highlight."),
    ("OBS conectado", "OBS connected"),
    ("O serviço em execução é de uma versão anterior, sem o OBS: saia pela bandeja e abra de novo.", "The running service is an older version without OBS: quit it from the tray and start it again."),
    ("OBS não conectado. No OBS: Ferramentas › Configurações do servidor WebSocket › Ativar. Endereço e senha em Preferências.", "OBS not connected. In OBS: Tools › WebSocket Server Settings › Enable. Address and password in Preferences."),
    ("Serviço parado: sem ele o OBS não recebe as teclas.", "Service stopped: without it OBS gets no key presses."),
    ("OBS Studio (WebSocket)", "OBS Studio (WebSocket)"),
    ("Endereço", "Address"),
    ("Porta", "Port"),
    ("Senha", "Password"),
    ("vazia se a autenticação estiver desligada", "empty if authentication is off"),
    ("O serviço conecta sozinho quando alguma tecla usa o OBS. Padrão: este PC, porta {}.", "The service connects by itself when a key uses OBS. Default: this PC, port {}."),
    ("OBS: {}", "OBS: {}"),
    ("OBS: {} · {}", "OBS: {} · {}"),
    ("Escolha a cena ou a entrada do OBS", "Choose the OBS scene or input"),
    ("Aparelho", "Device"),
    ("Brilho +", "Brightness +"),
    ("Brilho −", "Brightness −"),
    ("Comando", "Command"),
    ("Brilho", "Brightness"),
    ("Relógio", "Clock"),
    ("Mostra a hora e a data na tecla, atualizadas a cada minuto (no fuso do sistema).", "Shows the time and date on the key, updated every minute (system time zone)."),
    ("Roda no cmd (ex.: start ms-settings:). Sem janela; a saída não aparece.", "Runs in cmd (e.g. start ms-settings:). No window; output is not shown."),
    ("Roda no sh (ex.: playerctl play-pause, notify-send oi). A saída não aparece.", "Runs in sh (e.g. playerctl play-pause, notify-send hi). Output is not shown."),
    ("Linha de comando", "Command line"),
    ("Cada toque", "Each press"),
    ("Mais claro", "Brighter"),
    ("Mais escuro", "Dimmer"),
    ("Passo (%)", "Step (%)"),
    ("Comando vazio", "Empty command"),
    ("Roda: {}", "Runs: {}"),
    ("Brilho +{}%", "Brightness +{}%"),
    ("Brilho {}%", "Brightness {}%"),
    ("Relógio (hora e data)", "Clock (time and date)"),
    ("Digite o comando que a tecla roda", "Type the command this key runs"),
    ("Perfil e página", "Profile & page"),
    ("Ativar sozinho quando este app estiver em foco", "Switch to it when this app is focused"),
    ("ex.: obs, firefox", "e.g. obs, firefox"),
    ("Esta sessão não informa a janela ativa (GNOME e KDE no Wayland): use Hyprland, Sway, X11 ou Windows.", "This session does not expose the active window (GNOME and KDE on Wayland): use Hyprland, Sway, X11 or Windows."),
    ("Apps usados há pouco (clique para incluir):", "Recently focused apps (click to add):"),
    ("Exportar perfil…", "Export profile…"),
    ("Importar perfil…", "Import profile…"),
    ("Perfil do Keyforge", "Keyforge profile"),
    ("Perfil exportado: {}", "Profile exported: {}"),
    ("Não foi possível exportar: {}", "Could not export: {}"),
    ("Não foi possível importar: {}", "Could not import: {}"),
    ("Perfil “{}” importado", "Profile “{}” imported"),
    ("arquivo grande demais", "file too large"),
    ("sem pasta de configuração", "no config folder"),
    ("Próxima página", "Next page"),
    ("Página anterior", "Previous page"),
    ("Solte uma imagem PNG, JPG, SVG ou ICO", "Drop a PNG, JPG, SVG or ICO image"),
    ("Imagem na tecla {}", "Image on key {}"),
    ("Meio", "Middle"),
    ("Base", "Bottom"),
    ("Imagem", "Image"),
    ("Imagem (PNG, JPG, SVG, ICO)", "Image (PNG, JPG, SVG, ICO)"),
    ("PNG, JPG, SVG ou ICO. Também dá para soltar o arquivo sobre a tecla.", "PNG, JPG, SVG or ICO. You can also drop the file onto the key."),
    ("Buscar ícone (ex.: microfone, câmera)", "Search icon (e.g. mic, camera)"),
    ("Nenhum ícone para “{}”. Tente em inglês.", "No icon for “{}”. Try another word."),
    ("{} ícones: busque por nome ou assunto.", "{} icons: search by name or topic."),
    ("Programa (caminho ou nome)", "Program (path or name)"),
    ("Próxima", "Next"),
    ("Página", "Page"),
    ("Página de destino", "Target page"),
    ("Página excluída", "Page deleted"),
    ("Página {}", "Page {}"),
    ("Reconectar", "Reconnect"),
    ("Recortar", "Cut"),
    ("Refazer", "Redo"),
    ("Renomear", "Rename"),
    ("Rótulo", "Label"),
    ("Sair", "Quit"),
    ("Salvando…", "Saving…"),
    ("Salvar", "Save"),
    ("Salvo", "Saved"),
    ("Segurar a partir de", "Hold after"),
    (
        "Sem aparelho conectado: vale a partir da próxima conexão.",
        "No device connected: applies from the next connection.",
    ),
    ("Sem nome", "Unnamed"),
    ("Sem ícone", "No icon"),
    (
        "Suas alterações ficam salvas e vão ao aparelho ao reconectar.",
        "Your changes are saved and reach the device when it reconnects.",
    ),
    ("Tamanho da fonte", "Font size"),
    ("Tecla de mídia", "Media key"),
    ("Tecla desconhecida: {}", "Unknown key: {}"),
    ("Tecla {} copiada", "Key {} copied"),
    ("Tecla {} limpa", "Key {} cleared"),
    ("Tecla {} substituída", "Key {} replaced"),
    ("Tecla {} testada", "Key {} tested"),
    ("Tecla {}, {}", "Key {}, {}"),
    ("Teclas trocadas", "Keys swapped"),
    ("Tema", "Theme"),
    ("Testar", "Test"),
    ("Texto", "Text"),
    ("Texto na tecla (ex.: Mudo)", "Text on the key (e.g. Mute)"),
    ("URL", "URL"),
    (
        "Ver o estado ligado na prévia",
        "Show the on state in the preview",
    ),
    ("Versão {}", "Version {}"),
    ("Vol +", "Vol +"),
    ("Vol -", "Vol -"),
    ("Vol −", "Vol −"),
    ("Volume +", "Volume +"),
    ("Volume −", "Volume −"),
    ("Web", "Web"),
    ("Webhook", "Webhook"),
    ("sem texto", "no text"),
    ("vazia", "empty"),
    ("Área de trabalho", "Desktop"),
    ("Ícone", "Icon"),
    ("● Gravar atalho", "● Record shortcut"),
    ("Gravar atalho", "Record shortcut"),
    (
        "● Pressione as teclas… (Esc cancela)",
        "● Press the keys… (Esc cancels)",
    ),
    ("Toque curto e longo com ações diferentes", "Short press and long press with different actions"),
    ("Dois toques rápidos disparam outra ação", "Two quick presses trigger another action"),
    ("Com a tecla Super (Windows)", "With the Super (Windows) key"),
    ("Clique duplo", "Double tap"),
    ("Fazer outra ação no clique duplo", "Do another action on double tap"),
    ("Tempo entre os toques", "Time between taps"),
    (
        "O toque simples desta tecla espera esse tempo antes de agir, para saber se vem o segundo.",
        "This key's single tap waits this long before acting, to know whether a second one comes.",
    ),
    ("Escolha a ação do clique duplo, ou desative-a", "Choose the double tap action, or turn it off"),
    ("Menu do Omarchy", "Omarchy menu"),
    ("Terminal", "Terminal"),
    ("Navegador", "Browser"),
    ("Arquivos", "Files"),
    ("Área 1", "Workspace 1"),
    ("Área 2", "Workspace 2"),
    ("Área 3", "Workspace 3"),
    ("Área 4", "Workspace 4"),
    ("Próxima área", "Next workspace"),
    ("Área anterior", "Previous workspace"),
    ("Trocar tema", "Change theme"),
    ("Próximo fundo", "Next wallpaper"),
    ("Luz noturna", "Night light"),
    ("Não perturbe", "Do not disturb"),
    ("Manter ligado", "Stay awake"),
    ("Saída de som", "Sound output"),
    ("Gravar tela", "Record screen"),
    ("Copiar texto da tela", "Copy text from screen"),
    ("Área de transferência", "Clipboard"),
    ("Emojis", "Emojis"),
    ("Banco de sons", "Sound bank"),
    ("Roda um comando", "Runs a command"),
    ("Chama um webhook", "Calls a webhook"),
    ("Importar “{}”?", "Import “{}”?"),
    ("Importar", "Import"),
    ("Cancelar", "Cancel"),
    ("Exportar sem webhooks…", "Export without webhooks…"),
    (
        "As teclas deste perfil fazem isto no seu PC quando apertadas. Importe só se reconhecer tudo.",
        "This profile's keys do this on your PC when pressed. Import only if you recognize everything.",
    ),
    (
        "Para compartilhar: os endereços e corpos dos webhooks, que costumam ter senhas, ficam de fora.",
        "For sharing: webhook addresses and bodies, which often hold passwords, are left out.",
    ),
    ("Conexão instável.", "Unstable connection."),
    (
        "Caiu {} vezes em 5 min. Troque o cabo ou a porta USB (sem hub).",
        "Dropped {} times in 5 min. Change the cable or USB port (no hub).",
    ),
    ("O que fazer", "What to do"),
    ("Escolha o banco e o som", "Choose the bank and the sound"),
    ("Parar todos", "Stop all"),
    ("Um arquivo", "One file"),
    (
        "Esta tecla só guarda a lista. Para tocar, use \"Som do banco\" em outra tecla.",
        "This key only holds the list. To play it, use \"Bank sound\" on another key.",
    ),
    ("Sons", "Sounds"),
    ("Som do banco", "Bank sound"),
    ("Banco", "Bank"),
    ("Copiar sons de", "Copy sounds from"),
    ("Som {}: {}", "Sound {}: {}"),
    (
        "Nenhum banco de sons ainda: configure uma tecla \"Banco de sons\" e escolha-o aqui.",
        "No sound banks yet: set up a \"Sound bank\" key and pick it here.",
    ),
    ("Volume", "Volume"),
    ("Parar todos os sons", "Stop all sounds"),
    ("Mata todos os processos de som em execução", "Kills all running sound processes"),
    ("Banco: {}", "Bank: {}"),

    ("Banco {}: som {}", "Bank {}: sound {}"),

    ("Escolher arquivo", "Choose file"),
    // Acessibilidade: nomes falados, atalhos de teclado, alto contraste e movimento.
    ("Destino", "Target"),
    ("Trocar de banco", "Switch bank"),
    ("Trocar:", "Switch:"),
    ("Som {}", "Sound {}"),
    ("Remover som", "Remove sound"),
    ("Adicionar som", "Add sound"),
    ("Pressione as teclas… (Esc cancela)", "Press the keys… (Esc cancels)"),
    ("Aplica na tecla {}", "Applies to key {}"),
    ("Biblioteca de ações", "Action library"),
    ("Tecla selecionada", "Selected key"),
    ("Tecla {} movida para a {}", "Key {} moved to {}"),
    ("Alt Setas", "Alt Arrows"),
    ("mover a tecla", "move the key"),
    ("Ctrl F", "Ctrl F"),
    ("buscar ação", "search actions"),
    ("F6", "F6"),
    ("voltar às teclas", "back to the keys"),
    ("Ctrl ,", "Ctrl ,"),
    ("preferências", "preferences"),
    ("Alto contraste", "High contrast"),
    ("No alto contraste o destaque é sempre amarelo", "In high contrast the accent is always yellow"),
    ("Outra cor de destaque", "Other accent color"),
    ("Tamanho da interface", "Interface size"),
    ("Ctrl + e Ctrl − também aumentam e diminuem, até a próxima abertura.", "Ctrl + and Ctrl − also zoom in and out, until the next launch."),
    ("Movimento", "Motion"),
    ("Reduzir movimento (sem deslizes nem transições)", "Reduce motion (no slides or transitions)"),
    ("Magenta", "Magenta"),
    ("Azul", "Blue"),
    ("Verde", "Green"),
    ("Âmbar", "Amber"),
    ("Violeta", "Violet"),
    ("Grafite", "Graphite"),
    ("Preto", "Black"),
    ("Del", "Del"),
    ("Ctrl C", "Ctrl C"),
    ("Ctrl V", "Ctrl V"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Primeiro literal de texto depois de `from`, sem passar do fim da instrução (`;`).
    fn literal_after(src: &str, from: usize) -> Option<String> {
        let rest = &src[from..];
        let seg = &rest[..rest.find(';').unwrap_or(rest.len())];
        let start = seg.find('"')?;
        let mut out = String::new();
        let mut chars = seg[start + 1..].chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => out.push(match chars.next()? {
                    'n' => '\n',
                    other => other,
                }),
                '"' => return Some(out),
                c => out.push(c),
            }
        }
        None
    }

    /// Todo texto que os arquivos-fonte passam por `t`, `tf` ou pelos componentes que traduzem.
    fn keys_used_in_sources() -> Vec<(String, String)> {
        let calls = [
            "widgets::section(",
            "widgets::pill(",
            "widgets::tab(",
            "widgets::status_chip(",
            "widgets::hint(",
            "widgets::name(",
        ];
        let mut found = Vec::new();
        for (name, src) in crate::test_support::sources_without_tests() {
            if name == "strings.rs" {
                continue;
            }
            let src = src.as_str();
            let mut at = 0;
            while let Some(i) = src[at..].find("t(\"").map(|i| i + at) {
                at = i + 3;
                let before = src[..i].chars().last().unwrap_or(' ');
                if !(before.is_alphanumeric() || before == '_') {
                    found.extend(literal_after(src, i).map(|k| (name.clone(), k)));
                }
            }
            for call in calls.iter().chain(&["tf("]) {
                let mut at = 0;
                while let Some(i) = src[at..].find(call).map(|i| i + at) {
                    at = i + call.len();
                    found.extend(literal_after(src, at).map(|k| (name.clone(), k)));
                }
            }
        }
        found.retain(|(_, k)| k.chars().filter(|c| c.is_alphabetic()).count() >= 2);
        found
    }

    #[test]
    fn every_text_used_by_the_interface_has_an_english_translation() {
        let missing: Vec<String> = keys_used_in_sources()
            .into_iter()
            .filter(|(_, k)| !table().contains_key(k.as_str()))
            .map(|(file, k)| format!("{file}: {k:?}"))
            .collect();
        assert!(missing.is_empty(), "sem tradução:\n{}", missing.join("\n"));
    }

    #[test]
    fn the_scan_actually_finds_texts() {
        assert!(keys_used_in_sources().len() > 60);
    }

    #[test]
    fn placeholders_match_between_languages() {
        for (pt, en) in EN {
            assert_eq!(pt.matches("{}").count(), en.matches("{}").count(), "{pt}");
        }
    }

    #[test]
    fn default_names_follow_the_language_and_user_names_are_untouched() {
        assert_eq!(localize_name("Default", false), "Padrão");
        assert_eq!(localize_name("Padrão", true), "Default");
        assert_eq!(localize_name("Page 1", false), "Página 1");
        assert_eq!(localize_name("Página 12", true), "Page 12");
        assert_eq!(localize_name("Perfil 2", true), "Profile 2");
        assert_eq!(localize_name("Profile 3", false), "Perfil 3");
        for mine in ["Jogos", "Page", "Page x", "Page 1 extra", "Default 2", ""] {
            assert_eq!(localize_name(mine, true), mine);
            assert_eq!(localize_name(mine, false), mine);
        }
    }

    #[test]
    fn the_table_has_no_duplicate_keys() {
        assert_eq!(EN.len(), table().len());
    }

    #[test]
    fn portuguese_is_returned_untouched_and_placeholders_are_filled_in_order() {
        assert_eq!(t("Salvo"), "Salvo");
        assert_eq!(tf("Tecla {} copiada", &[&3]), "Tecla 3 copiada");
        assert_eq!(tf("Tecla {}, {}", &[&1, &"vazia"]), "Tecla 1, vazia");
    }
}
