# ADR 0007: binding rusqlite com SQLite incorporada para o índice FTS5 derivado

Estado: aprovada; Fase 3 auditada independentemente pelo Muçarelo e integrada à main pelo PR #5 (merge commit `3d15fb310316a5c80653df12830c8ea4879e98cc`). Dependência exata compilada no Linux. Data: 23/12/2026.

## Escopo histórico

Esta ADR registra a decisão exata de dependências da linha de base da Fase 3 / beta 0.2. Seus pins de produção foram substituídos para a candidata 1.0 pela [ADR 0011](0011-atualizacao-dependencias-1.0.md). As medições históricas e a prova de plataforma abaixo continuam sendo registros daquele conjunto anterior de dependências.

## Contexto

A ADR 0002 seleciona SQLite FTS5 como índice de busca descartável e reconstruível, mas deliberadamente não aprovou uma binding Rust por inércia. O produto precisa manter Rust 1.88 como versão mínima, fornecer FTS5 de forma consistente em Linux/macOS/Windows e evitar depender de recursos opcionais da SQLite instalada no sistema hospedeiro.

## Decisão

Usar a versão exata rusqlite 0.40.2, que resolve para libsqlite3-sys 0.38.2 em alvos não WASM, com a configuração:

    rusqlite = { version = "=0.40.2", default-features = false, features = ["bundled"] }

Essa linha suporta o MSRV Rust 1.88 do projeto. A linha mais nova 0.44 exige Rust 1.89; adotá-la alteraria silenciosamente o contrato de compatibilidade. Fixar a versão selecionada torna explícita a decisão de build; uma atualização posterior exige revisar MSRV, disponibilidade do FTS5, licenças e custos medidos de binário/build.

O recurso bundled compila SQLite junto com a aplicação, em vez de depender de uma SQLite do sistema cuja opção de compilação FTS5 pode estar desabilitada ou cuja versão pode ser diferente. O script de build de libsqlite3-sys 0.38.2, resolvido por rusqlite 0.40.2, passa explicitamente `-DSQLITE_ENABLE_FTS5` ao compilador C. Os recursos padrão de rusqlite ficam desabilitados; somente o caminho SQLite incorporado é ativado.

## Revisão da dependência e licença

- rusqlite é uma binding Rust mantida ativamente e possui versões upstream posteriores; 0.40.2 foi selecionada por compatibilidade com MSRV, não por ser a versão mais nova.
- rusqlite e libsqlite3-sys usam licenciamento compatível com MIT.
- A própria SQLite está em domínio público.
- A dependência fornece a fronteira Rust/SQLite e o mecanismo FTS5 necessário. Percurso de arquivos, parsing Markdown, extração de metadados, fingerprinting, validação e parsing de opções de consulta permanecem no código existente ou na biblioteca padrão Rust.
- SQLite do sistema foi rejeitada porque a disponibilidade do FTS5 e a versão não são garantidas de forma consistente nas máquinas de desenvolvimento e plataformas-alvo.

Referências upstream:
- https://crates.io/crates/rusqlite/0.40.2
- https://github.com/rusqlite/rusqlite/releases/tag/0.40.2
- https://github.com/rusqlite/rusqlite/blob/v0.40.2/Cargo.toml
- https://github.com/rusqlite/rusqlite/blob/v0.40.2/libsqlite3-sys/build.rs
- https://github.com/rusqlite/rusqlite/tree/master/libsqlite3-sys

## Relação com o spike da Fase 0

O spike descartável original da Fase 0 usou rusqlite 0.32 com bundled-full. A execução GitHub Actions #23 passou no smoke FTS5 em Linux, macOS e Windows, incluindo a correspondência portuguesa cafe/Café e uma consulta inglesa deployment. Isso demonstra a viabilidade do desenho FTS5 e da abordagem com binding Rust nas três plataformas-alvo; não demonstra que a versão exata de produção 0.40.2 já tenha sido compilada nas três.

A Fase 3, portanto, não reutiliza o spike como código de produto nem trata sua escolha de dependência como pré-aprovada. A versão de produção é justificada separadamente acima. A compilação exata 0.40.2 foi comprovada localmente no Linux para a Fase 3. A validação Windows/macOS dessa versão está adiada conforme a ADR 0008, até depois de o responsável aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. O spike multiplataforma anterior não elimina essa prova pendente.

## Custo e evidências

Incorporar SQLite adiciona uma etapa de compilação C nativa e deve aumentar o tempo de build e o tamanho do executável em comparação ao binário anterior. Esses custos foram medidos no container Linux de Marcelo. O build Release limpo levou 582,784 segundos reais (975,971 segundos de CPU do usuário e 51,006 segundos de CPU do sistema). O executável resultante foi listado como 13 MB; size informou text 9.807.253, data 368.584 e bss 2.704 bytes (10.178.541 no total). O benchmark Release mais recente com 10 mil notas gerou o corpus em 199,40 ms, reconstruiu o índice em 1,50 s e mediu busca ponta a ponta p50 de 202,94 ms / p95 de 218,33 ms em nove invocações reais da CLI. Recall@10 foi 18/18 (1,000).

Não foi capturado um executável de referência da Fase 2, portanto não se afirma delta incremental do tamanho do binário. O p95 com nove amostras é uma estimativa de amostra pequena. Ambiente completo, evidências e limitações estão no relatório da Fase 3. A dependência exata só foi compilada no Linux. A prova Windows/macOS dessa versão está adiada conforme a ADR 0008, até depois de o responsável aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório; não é um gate pré-beta para o beta privado Linux atual. A evidência da Fase 0 está no relatório da Fase 0, execução #23. O código portável continua obrigatório, mas não há alegação de execução comprovada em Windows/macOS.
