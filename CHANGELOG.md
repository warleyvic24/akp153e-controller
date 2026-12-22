# Changelog — Keyforge (AKP153E Controller)

Todas as mudanças notáveis deste projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.0.0/),
e este projeto adota [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Corrigido
- A tecla que virava "Site" ao trocar o tipo da ação ficava sem o ícone do site
- O ícone do site não voltava ao limpar a tecla e pôr o mesmo site de novo, nem aparecia numa segunda tecla
  com o mesmo endereço; e trocar o endereço deixava o ícone do site antigo
- "Apagar a tela sem uso" gravava a posição na lista em vez dos minutos ("Após 5 min" virava 2 min)
- Renomear uma pasta pelo menu punha "Pasta: " no nome dela
- Excluir uma página antes da aberta mudava a página aberta
- Mover e excluir página, e excluir perfil, aparecem desligados quando não teriam efeito; mover pula as pastas
- Imagem com nome de arquivo comprido empurrava os botões para fora do painel
- Multi-ação sem passos (ou com um passo incompleto) e segundo toque sem ação são apontados na tecla

### Adicionado
- Seletor "Tocar / Segurar / 2 toques" no painel da tecla, com um ponto nos gestos em uso (Ctrl+1 a Ctrl+3)
- Categorias da biblioteca abrem e fecham com um clique, e o editor lembra quais ficaram abertas
- Duplicar página e duplicar perfil
- Botão "⋯" ao lado das páginas, com o menu que só existia no clique direito
- Biblioteca: Atalho, Digitar texto, Multi-ação, Próxima página, Página anterior, Ir para página e Trocar perfil
- A ação que ainda precisa de uma escolha abre a aba Ação

### Removido
- Biblioteca: "Página 1", "Página 2", "Perfil 1" e "Perfil 2" (não funcionavam sem a página ou o perfil), "+ Ação
  personalizada" (era um atalho vazio), "Banco de sons" e "Som do banco" (são modos da ação Som)
- Repetidos: os itens de página no menu "Gerenciar", "Reconectar" nas Preferências e a pasta de logs no selo do topo
- Biblioteca: a seção "Edição" (Copiar, Colar, Recortar, Desfazer, Salvar: use "Atalho") e "Área 1" a "Área 4" do
  Omarchy. As teclas já configuradas com elas continuam funcionando; o modelo "Trabalho" fica com 11 teclas
- O nome "Keyforge" escrito na barra e a luz de conexão desenhada no aparelho (o selo da barra já diz o estado)
- Textos de ajuda que só repetiam o que a tela mostra, no palco, na biblioteca, no inspetor e nas Preferências

### Alterado
- Cor da tecla: uma cor só, em vez de sete amostras mais "Outra"; a do ícone e do texto foi para "Ícone e imagem"
- O painel da tecla é uma coluna só, sem abas: nome editável no topo, ação do gesto, cor; ícones e dois estados
  recolhidos. Escolher a ação liga o gesto e "Nenhuma" o desliga, sem caixas de marcar
- Barra: "Gerenciar" virou o "⋯" ao lado do perfil, e o "?" dos atalhos foi para perto das Preferências
- Tecla vazia: a mesma linha "Trocar ▾" das outras, em vez da grade aberta com todos os tipos
- O topo do inspetor não repete a ação, que está no campo logo abaixo
- Aparência: posição e tamanho da fonte só aparecem com o rótulo à mostra; o tamanho é só a barra
- Palco: em repouso, a tecla vazia mostra só o "+"; os atalhos ficam sempre no "?"; "Organizar cores" foi para o
  menu "⋯" da página

## [0.1.2] — 2026-12-20

### Corrigido
- "Reconectar" com o aparelho ausente não fazia nada: o pedido era descartado e a próxima tentativa só vinha
  depois da espera (até 8 s). Agora tenta na hora
- O log só dizia "reconexão pedida"; agora registra o motivo da ausência uma vez e o resultado de cada
  "Reconectar" que não achou o aparelho
- Linux (Wayland): atalhos com Shift e letra, número ou símbolo chegavam sem os modificadores
  (Ctrl+Shift+M virava um "m")
- Linux: apps do XWayland podiam receber a mesma tecla duas vezes
- "Pressione/segure" e "Clique duplo" não faziam nada ao apertar a tecla: as teclas que os usavam
  agora têm a ação em "Ao segurar" e em "Clique duplo"
- Importar um perfil desliga as trocas de perfil também dentro de multi-ações
- A aba Aparência e títulos com resumo longo passavam da borda do painel, e nomes longos da grade de ações se sobrepunham

### Adicionado
- Atalhos com Home, End, PageUp, PageDown, Insert, F13 a F24 e símbolos, também no gravador
- Opção "Com a tecla Super" nos atalhos
- Omarchy: 20 ações prontas na biblioteca (áreas de trabalho, menu, terminal, tema, luz noturna, gravar tela...)
- Ao importar um perfil, o editor mostra os comandos, programas, webhooks, sites e textos que ele traz e pede
  confirmação
- "Exportar sem webhooks", para compartilhar um perfil sem os endereços e corpos
- Aviso no editor quando o aparelho cai 3 vezes ou mais em 5 minutos (cabo ou porta)
- O aviso de desconectado diz o motivo: aparelho no USB, mas que o sistema não ativou (cabo, porta ou hub;
  `error -71`), ou encontrado mas sem acesso (permissão ou outro programa). O `--probe` também o diz
- O `status` da porta de controle ganha o campo opcional `absence` (`unplugged`, `no-hid`, `open-failed`);
  editor e serviço de versões diferentes continuam se entendendo
- Clique duplo em qualquer tecla, ao lado de "Ao segurar"; o toque simples dessa tecla espera a janela

### Removido
- Métricas Prometheus (`/metrics`) e o perfilador `puffin`; o log e o `/health` continuam
- Configuração do instalador MSI: dependia de uma ferramenta que não existe, e a tag `v0.1.1` não gerou release
- Regressão visual do CI, que nunca reprovava

### Alterado
- Falha ao abrir um aparelho conectado (ex.: sem permissão) aparece no log
- A grade de ações tem 19 tipos em vez de 24: as quatro de som ficam em "Som"; teclas já configuradas continuam iguais
- O pacote Arch usa a versão do `Cargo.toml`
- Linux: a porta de controle recusa conexões quando não consegue ler `/proc/net/tcp` (antes aceitava sem
  saber o dono)
- Dependências com falhas de segurança conhecidas atualizadas: `serde_json` 1.0.157 (RUSTSEC-2026-0649,
  -0650 e -0659; lê perfis importados) e `url` 2.5.9 (RUSTSEC-2026-0592); seis versões retiradas pelos autores
  trocadas, e `ab_glyph` 0.2.33 para acompanhar o `owned_ttf_parser` 0.25.3
- Versão 0.1.2: o pacote 0.1.1 instalado em 2026-12-14 já trazia estas mudanças, diferentes da tag `v0.1.1`

### Correção deste registro
- A 0.1.1 anunciava aviso ao importar perfil, exportação sem segredos (os dois só chegam na próxima versão) e porta de controle por socket Unix ou
  named pipe. Nada disso foi implementado; o que vale está no `SECURITY.md`

## [0.1.1] — 2026-11-02

### ✨ Adicionado
- **Segurança (P0):** Tokens de webhook removidos dos logs — apenas `scheme://host` são registrados
- **Observabilidade:** `tracing` com spans estruturados para USB, render, save e controle
- **Observabilidade:** Endpoint `/health` na porta 47153 (HTTP e comando de controle)
- **Observabilidade:** Métricas Prometheus (frames enviados, tempo de render, erros USB, reconexões)
- **Observabilidade:** Rotação de log (10 MB × 5 arquivos, permissão 0600)
- **Observabilidade:** Nomes de threads (`usb-poller`, `usb-events`, `control`, `obs`, etc.)
- **Observabilidade:** Suporte opcional a `puffin` profiling via feature `profiling`
- **Performance:** Cache de imagem LRU (50 MB, `RwLock`) para imagens decodificadas
- **Performance:** Cache de GIF com frames em memória e correção de bug de escala de cinza
- **Performance:** Save assíncrono via canal `mpsc` — não trava a thread da UI
- **Performance:** Hash JPEG BLAKE3 por tecla para pular redesenho de teclas inalteradas
- **Performance:** `busctl` com timeout de 5 segundos
- **Performance:** TTL de 1 hora para cache de capas de música
- **Documentação:** `CONTRIBUTING.md` com guia de contribuição
- **Documentação:** Release notes detalhados na tag `v0.1.1`

### 🐛 Corrigido
- CI/CD Windows: release era criada *depois* dos uploads (upload_url não existia)
- CI/CD Windows: `actions/upload-release-asset@v1` (depreciado) substituído por `softprops/action-gh-release@v2`
- Erro de compilação E0382 em `src/telemetry/health.rs` (borrow de valor movido)
- Warns de código morto em `src/graphics/cache.rs` e `src/graphics/gif.rs`

### 🔧 Alterado
- Tipos de erro tipados com `thiserror`: `UsbError`, `ConfigError`, `AudioError`, `ShellError`
- Mutex padrão usa `crate::sync::lock()` com recuperação de mutex envenenado
- 7 chamadas `unwrap()`/`expect()` removidas dos caminhos de produção
- 20 blocos `unsafe` com comentário `// SAFETY:` documentado

---

## [0.1.0] — 2026-10-31

### ✨ Adicionado
- Versão inicial do Keyforge para AKP153E
- Suporte a Linux (service + editor)
- Suporte a Windows
- Protocolo USB versionado para o aparelho
- Editor GUI com egui/eframe
- Mixer de áudio (pactl Linux / Core Audio Windows)
- Controle de OBS via WebSocket
- Configuração atômica com migração de esquema (v1→v5)

---

*Versões anteriores não seguem este formato de changelog.*
