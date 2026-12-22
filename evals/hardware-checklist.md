# Verificação no aparelho

O que os testes automáticos não provam. Faça com o serviço rodando (`keyforge.exe --background`) e o aparelho conectado; anote o resultado e a data em cada item.

**Atalho:** `keyforge --selftest` (ou Preferências > Diagnóstico > Testar aparelho) cobre os itens 2, 3, 4 (a parte da soltura), 8 em parte, 9 e 16 em parte: o aparelho pede cada tecla, uma pressão longa e responde SIM/NÃO sobre o brilho e a lateral. O resultado fica em `selftest.txt`, na pasta da config.

Preparação: abra o editor, ponha uma ação visível em cada botão testado (por exemplo "Mudo" na tecla 1).

| # | O que verificar | Como | Esperado | Resultado |
|---|---|---|---|---|
| 1 | Imagem em todas as 15 teclas | `keyforge.exe --probe`, depois olhe o aparelho | Cada tecla mostra a imagem configurada, sem corte nas bordas | não verificado |
| 2 | Aperto chega ao programa | Aperte uma tecla com a ação "Mudo" | O volume muda uma vez | aperto das 15 teclas ok em 2026-12-20 (autoteste, Linux, 0.1.2) e em 2026-10-31 pelos itens 12 e 14; a ação "Mudo" em si não verificada |
| 3 | Soltura chega ao programa | Segure a tecla por 2 s e solte | Nada acontece antes de soltar; a ação roda ao soltar | soltura chega ao programa: ok 2026-12-20 (autoteste, pressão de 1809 ms medida do aperto à soltura); a ação ao soltar não verificada |
| 4 | Pressão longa | Configure "Ao segurar" em outra ação; segure por mais que o limite (500 ms) | Roda a ação longa, não a curta | pressão longa detectada: ok 2026-12-20 (autoteste); a ação longa no lugar da curta não verificada |
| 5 | Troca de página pelo aparelho | Tecla com "Página 2" | O aparelho redesenha as 15 teclas da página 2 e o editor aberto não desfaz a troca ao salvar | não verificado |
| 6 | Reconexão | Desligue e religue o cabo USB | O editor mostra CONECTADO de novo e as imagens voltam sozinhas | não verificado |
| 7 | Encerrar o serviço à mão | Encerre o processo `--background` no Gerenciador de Tarefas | Nada reinicia (isso não é pânico); abra de novo pela bandeja ou pelo início automático | não verificado |
| 8 | Lateral sem teclas | Toque e aperte a faixa lateral, à direita das 15 teclas | Nada acontece: no AKP153E ela é só uma tela (ver abaixo) | não verificado |
| 9 | Brilho | Preferências > Brilho do aparelho: arraste de 100% até 5% e volte | O aparelho escurece e clareia ao salvar, sem reiniciar nem apagar as imagens; após reconectar o cabo, volta ao último valor | brilho muda no aparelho: ok 2026-12-20 (autoteste); pelas Preferências e após reconectar, não verificado |
| 10 | Tecla afunda | Segure qualquer tecla com ação | Enquanto segura, a imagem fica menor sobre preto; ao soltar, volta ao normal | ok em 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 11 | Descanso da tela | Preferências > Apagar a tela sem uso: 1 min; espere 1 min sem tocar | A tela apaga; o primeiro toque só acende (a ação não roda); o segundo roda | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 12 | Teclas de brilho | Biblioteca > Aparelho > "Brilho −" numa tecla; aperte 3 vezes | O aparelho escurece 10% a cada toque; as Preferências mostram o valor novo | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 13 | Relógio | Biblioteca > Aparelho > "Relógio" | A tecla mostra a hora e a data e muda sozinha na virada do minuto | ok em 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 14 | OBS | Ligue o WebSocket do OBS (Ferramentas > Configurações do servidor WebSocket); tecla "Gravar" | O OBS começa a gravar e a tecla fica vermelha; outro toque para e ela volta | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 15 | Perfil automático | Perfil e página > "Ativar sozinho quando este app estiver em foco": escolha um app recente | Ao focar o app, o aparelho troca de perfil; ao sair dele, volta ao anterior | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 16 | Tela lateral | Clique na faixa à direita das teclas no editor > "Nome da página"; depois "Imagem" com uma foto | A faixa do aparelho mostra o nome da página (e os pontos), e depois a foto inteira, sem emendas nem corte; trocar de página atualiza | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 17 | Volume ao vivo | Teclas Vol+, Vol− e Mudo (Biblioteca > Mídia); mude o volume pelo teclado do PC | Em até 2 s as três mostram a % nova e a barra; com o mudo ligado, Mudo fica vermelha e diz MUDO | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 18 | Tocando agora | Tecla Play/Pause; toque uma música no Spotify ou navegador (Linux) | A tecla mostra a capa, o título e o artista; pausar troca o símbolo do canto em até 2 s | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 19 | Monitor do sistema | Biblioteca > Aparelho > "Monitor"; outra tecla Monitor em "CPU" | As barras e números mudam a cada ~2 s; rode algo pesado e a barra da CPU fica âmbar/vermelha | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 20 | Lateral "Sistema" | Faixa lateral no editor > "Sistema" | A faixa mostra CPU, RAM e temperatura em pé, atualizando sem piscar as teclas | ok 2026-10-31 (usuário, Linux, AKP153E 0300:3010) |
| 21 | Embelezar página | Rodapé do palco > "Embelezar página" | Teclas ganham cor por categoria e degradê no editor e no aparelho; Ctrl+Z volta como estava | funciona; usuário prefere fundo preto puro (gosto pessoal, não defeito) |
| 22 | Clique duplo | Painel da tecla > "2 toques" com outra ação; toque uma vez e depois duas vezes rápido | Um toque faz a ação normal (após ~0,3 s); dois rápidos fazem só a do clique duplo | não verificado |
| 23 | Conexão instável | Com o editor aberto, tire e ponha o cabo 3 vezes em menos de 5 min | Aviso "Conexão instável" com a contagem, mesmo com o aparelho de volta; some após 5 min sem quedas | não verificado |

## Tela lateral (atualizado em 2026-10-31)

- **Fonte nova:** [bodyboarder2528/opendeck-akp153e-sac](https://github.com/bodyboarder2528/opendeck-akp153e-sac) (`bridge.cs`, 27/28-10-2026), testado num AKP153E rev. 2 `0300:3010`: a faixa é uma tela de ~82 x 400 px que recebe imagens pelas posições 5, 11 e 17 da grade 3 x 6 (aparelho 15, 16, 17), cada uma uma faixa de 82 x 200 a partir das linhas 0, 146 e 219 (a seguinte cobre a anterior); mesma rotação das teclas; imagens acima de 3 KB em sequência derrubam a tela para o logo de inicialização.
- **Implementado** em `graphics/side.rs` (modos: nada, nome da página, relógio, sistema, imagem), por página. Item 16 da tabela acima.

### Pesquisa anterior (2026-10-24)

- No AKP153E a lateral é uma faixa LCD decorativa, sem botões. As "3 teclas extras" do protocolo (18 = 15 + 3) são botões físicos só da revisão AKP153R. Fontes: [Aiacos/ajazz-control-center](https://github.com/Aiacos/ajazz-control-center) (`docs/protocols/streamdeck/akp153.md`) e [lukasMega/DeckBridge](https://github.com/lukasMega/DeckBridge), que mapeou só 15 teclas no `0300:3010` em hardware real.
- A única forma documentada de pôr imagem nela é o comando `LOG` ([ajazz-sdk em mistweaverco/opendeck-ajazz](https://github.com/mistweaverco/opendeck-ajazz)): grava o **logo de inicialização** de 854×480 (a tela inteira, não só a lateral). Por ser logo de inicialização, deve ir para a flash; regravar a cada troca de página a desgastaria.
- Não implementado, porque falta: o formato do `LOG` no protocolo v3 (pacote de 1024) do `0300:3010`; se a imagem é JPEG ou RGB cru (o cabeçalho v1 `LOG 00 12 C3 C0 01` anuncia 854×480×3 bytes, mas o código a marca como JPEG); e um comando confirmado que restaure o logo original. Um envio errado pode deixar um logo de inicialização corrompido.
- Como o app oficial mostra CPU/memória ao vivo na lateral não está em nenhuma documentação pública.

Para registrar um resultado, troque "não verificado" por `ok AAAA-MM-DD` ou descreva o defeito. Um defeito vira uma issue (modelo "Defeito") com a saída de `keyforge.exe --probe`.

## Quedas do USB (aberto)

2026-12-14, Linux: 25 quedas em 2 minutos (11:38 a 11:40), com `device not accepting address ... error -71` no
`journalctl -k`, e nenhuma nos 90 s observados depois. Parte delas aconteceu antes de o Keyforge reconectar, o que
aponta para cabo, porta ou aparelho. Mesmo sintoma de 2026-10-29 (`docs/LINUX.md`). Falta repetir em outra porta, direto
no computador, com outro cabo de dados.

2026-12-20, Linux: o aparelho ficou no USB sem interface HID (`can't set config #1, error -71` no kernel,
nenhum `hidraw`), e "Reconectar" não tinha efeito visível. O serviço agora diz o motivo ("O aparelho não
respondeu ao USB", também no log e no `--probe`) e "Reconectar" tenta na hora. `--probe` conferido nesse
estado em 2026-12-20; o aviso no editor com o serviço novo ainda não (o aparelho voltou sozinho às 23:09 e não travou de novo). Com a
0.1.2 instalada, "Reconectar" reconectou em 0,1 s e o autoteste passou sem falhas (23:40).

## Pendências de código

- Senha do OBS no chaveiro do sistema, em vez de texto puro na config.
- Porta de controle no Windows: conferir o dono do outro processo, como no Linux.
- Conferir o editor com leitor de tela (Orca e NVDA).
