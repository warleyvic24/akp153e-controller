# Como contribuir

1. Crie um branch a partir de `linux-port` e abra o PR para ele.
2. Siga as convenções do [`CLAUDE.md`](CLAUDE.md) (camadas, nomes em inglês, comentários em português) e, na interface, o [`docs/DESIGN.md`](docs/DESIGN.md).
3. Antes do commit, tudo isto precisa passar (o CI confere no Linux e no Windows):

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo deny check
```

Mudança visível ao usuário entra no [`CHANGELOG.md`](CHANGELOG.md). O que mexe no USB precisa de prova no aparelho: anote em [`evals/hardware-checklist.md`](evals/hardware-checklist.md).

Falha de segurança: veja [`SECURITY.md`](SECURITY.md), não abra issue pública.
