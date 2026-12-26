# ADR 0011: atualização de dependências para a candidata 1.0

- Estado: Aprovada para a candidata 1.0
- Data: 2026-12-26
- Responsável pela decisão: Marcelo
- Substitui: os pins exatos de produção registrados na ADR 0007, somente para a candidata 1.0

## Contexto

A ADR 0007 registra a escolha de dependências de produção feita para a linha de base da Fase 3 / beta 0.2. A candidata 1.0 exige uma atualização do binding SQLite e do parser YAML. A versão anterior `libsqlite3-sys 0.38.2` foi afetada pelo advisory RUSTSEC-2026-0459 / CVE-2026-119375. A dependência YAML anterior também trazia a implementação `unsafe-libyaml` para a árvore de dependências.

## Decisão

A candidata 1.0 utiliza:

- `rusqlite = "=0.41.0"`, com recursos padrão desabilitados e `bundled` habilitado.
- `libsqlite3-sys 0.39.1`, resolvido pela versão selecionada de rusqlite.
- `serde-saphyr = "=3.2.0"`, com recursos padrão desabilitados e serialização/desserialização habilitadas.
- Rust 1.89 como MSRV do pacote, conforme a declaração `rust-version`.

A dependência antiga `serde_yaml_ng` e `unsafe-libyaml` foram removidas. SQLite continua incorporada, com FTS5 habilitado. A representação interna dos metadados continua sendo `serde_json::Value`; o parser e o serializador preservam o contrato estabelecido de frontmatter, incluindo tratamento estrito de booleanos, números com zeros à esquerda como strings, rejeição de chaves duplicadas, suporte a merge keys e rejeição de tags não suportadas.

Esta ADR atualiza a escolha de dependências para a candidata 1.0. Ela não reescreve a decisão histórica da Fase 3 nem afirma que o novo conjunto exato de dependências foi validado em Windows ou macOS.

## Registro de verificação

O lockfile da candidata 1.0 contém 123 entradas de pacotes. O responsável executou `cargo audit` contra a árvore de dependências candidata: 123 dependências foram examinadas e nenhuma vulnerabilidade ou advertência foi reportada. As dependências exatas selecionadas foram compiladas e testadas no Linux. A validação de runtime e empacotamento em Windows/macOS permanece adiada conforme a ADR 0008.

## Consequências

- A candidata 1.0 exige Rust 1.89 ou superior.
- Futuras alterações nas dependências SQLite ou YAML exigem nova revisão de MSRV, comportamento FTS5, compatibilidade do parser, licenças, advisories de segurança e custo de compilação.
- Contagens do inventário de dependências pertencem a uma revisão específica do lockfile e não devem ser apresentadas como números permanentes.
