# Changelog — Keyforge (AKP153E Controller)

Todas as mudanças notáveis deste projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.0.0/),
e este projeto adota [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Corrigido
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
- Clique duplo em qualquer tecla, ao lado de "Ao segurar"; o toque simples dessa tecla espera a janela

### Removido
- Métricas Prometheus (`/metrics`) e o perfilador `puffin`; o log e o `/health` continuam
- Configuração do instalador MSI: dependia de uma ferramenta que não existe, e a tag `v0.1.1` não gerou release
- Regressão visual do CI, que nunca reprovava

### Alterado
- Falha ao abrir um aparelho conectado (ex.: sem permissão) aparece no log
- A grade de ações tem 19 tipos em vez de 24: as quatro de som ficam em "Som"; teclas já configuradas continuam iguais
- O pacote Arch usa a versão do `Cargo.toml`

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
