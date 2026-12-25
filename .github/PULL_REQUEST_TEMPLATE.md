# Pull request / Solicitação de integração

## English

**Summary**

**Approved phase and scope**
<!-- Link the approved brief or ADR. Do not use a PR to silently expand scope. -->

**Implementation details**

**Verification performed**
- [ ] cargo fmt --all -- --check
- [ ] cargo test --all-targets -- --nocapture
- [ ] cargo build --release --locked
- [ ] git diff --check

Record exact commands and actual results. Mark unchecked items and explain why they were not run. GitHub Actions CI is paused; do not dispatch workflows without explicit owner authorization.

**Data and security**
- [ ] No real personal notes, project data, credentials or secrets were added.
- [ ] No automatic Git commit/push, destructive operation or scope expansion was introduced.
- [ ] Portability requirements were preserved.

## Português (Brasil)

**Resumo**

**Fase aprovada e escopo**
<!-- Link para o brief aprovado ou ADR. Não amplie o escopo silenciosamente por meio de um PR. -->

**Detalhes da implementação**

**Verificações executadas**
- [ ] cargo fmt --all -- --check
- [ ] cargo test --all-targets -- --nocapture
- [ ] cargo build --release --locked
- [ ] git diff --check

Registre os comandos exatos e os resultados reais. Marque os itens não executados e explique o motivo. A CI do GitHub Actions está pausada; não dispare workflows sem autorização explícita do responsável.

**Dados e segurança**
- [ ] Nenhuma nota pessoal real, dado de projeto, credencial ou segredo foi adicionado.
- [ ] Nenhum commit/push Git automático, operação destrutiva ou ampliação de escopo foi introduzido.
- [ ] Os requisitos de portabilidade foram preservados.
