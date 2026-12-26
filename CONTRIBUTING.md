# Contributing / Como contribuir

## English

Engcrate remains a private, Linux-only beta on `main`; the separate `audit/final-code-docs` branch is a 1.0 candidate under owner evaluation. Contributions are limited to work explicitly authorized by the repository owner and the active phase scope.

Before proposing a change:

- Read the product specification, relevant ADRs, command/MCP contracts and current phase report.
- Do not change an accepted product decision silently. If implementation appears to require a contract change, write an ADR proposal and wait for explicit owner approval before coding.
- Keep Markdown as the canonical user-data format and Git synchronization manual.
- Do not add telemetry, hosted services, embedded AI, network listeners or agent write access.
- Keep code portable. Do not introduce Unix-only assumptions even though the current beta is Linux-only.
- Do not add dependencies without documenting purpose, license compatibility, maintenance status, test coverage and build/binary cost.
- Never add real personal notes, credentials, tokens, private project data or other secrets to source, tests, fixtures, examples or documentation.

Before submitting:

- Run cargo fmt --all -- --check.
- Run cargo test --all-targets -- --nocapture.
- Run cargo build --release --locked.
- Run git diff --check.
- Include the exact commands and actual results in the pull request. Do not report checks that were not run.
- Do not dispatch GitHub Actions. CI is paused and requires explicit owner authorization.
- Do not commit or push user instance data. Engcrate never performs automatic Git commits or pushes.

A pull request is not authorization to expand scope, change product contracts, merge, publish the repository or release a public build.

## Português (Brasil)

O Engcrate continua em beta privado, somente para Linux, na `main`; a branch separada `audit/final-code-docs` é uma candidata 1.0 em avaliação pelo responsável. Contribuições ficam limitadas ao trabalho explicitamente autorizado pelo responsável pelo repositório e ao escopo da fase ativa.

Antes de propor uma alteração:

- Leia a especificação do produto, as ADRs relevantes, os contratos da CLI/MCP e o relatório da fase atual.
- Não altere silenciosamente uma decisão aprovada. Se a implementação parecer exigir mudança de contrato, escreva uma proposta de ADR e aguarde autorização explícita antes de programar.
- Mantenha Markdown como formato canônico dos dados e a sincronização Git manual.
- Não adicione telemetria, serviços hospedados, IA embutida, listeners de rede ou escrita por agentes.
- Mantenha o código portável. Não introduza pressupostos exclusivos de Unix, embora o beta atual seja somente Linux.
- Não adicione dependências sem documentar finalidade, compatibilidade de licença, manutenção, cobertura de testes e custo de build/tamanho do binário.
- Nunca inclua notas pessoais reais, credenciais, tokens, dados privados de projetos ou outros segredos no código, testes, fixtures, exemplos ou documentação.

Antes de enviar:

- Execute cargo fmt --all -- --check.
- Execute cargo test --all-targets -- --nocapture.
- Execute cargo build --release --locked.
- Execute git diff --check.
- Inclua no pull request os comandos exatos e os resultados reais. Não declare verificações que não foram executadas.
- Não dispare GitHub Actions. A CI está pausada e exige autorização explícita do responsável.
- Não faça commit nem push de dados da instância do usuário. O Engcrate nunca executa commits ou pushes Git automaticamente.

Um pull request não autoriza ampliar escopo, alterar contratos do produto, fazer merge, publicar o repositório ou lançar uma versão pública.
