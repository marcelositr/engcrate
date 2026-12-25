# Fase 1 — template e núcleo

**Estado: APROVADA PELO MUÇARELO; FASE 1 ENCERRADA.** A auditoria aprovou a implementação no head de código `d0aa701` junto com a prova real do usuário no Linux. No encerramento da Fase 1, os commits adicionados depois do head de código auditado alteravam somente a documentação; nenhum modificava o código do produto. A validação Windows/macOS foi inicialmente programada para uma matriz pré-beta e posteriormente adiada pela ADR 0008. O PR #2 foi integrado à `main` em 23/12/2026 pelo merge commit `b2e61736f7a91c6536bb2050d90cd39673acd499`.

**Decisão sobre validação multiplataforma (decisão do responsável, 23/12/2026):** a prova de Windows e macOS foi adiada intencionalmente até o fim do ciclo de desenvolvimento, antes do beta, quando será executada uma única matriz completa Linux/macOS/Windows, somente após pedido explícito. A auditoria da Fase 1 será baseada na revisão do código, nos testes escritos e na prova real de execução local em Linux feita pelo usuário, registrada abaixo. A ausência de uma execução de CI **não** representa aprovação em Windows, macOS ou nas três plataformas. Windows/macOS continuam sem validação; esse risco foi assumido expressamente pelo responsável, sem alegação de compatibilidade comprovada.

Os dois workflows do repositório agora são exclusivamente manuais (workflow_dispatch): os gatilhos de push, pull request e outros disparos automáticos foram removidos. Nenhum workflow deve ser disparado sem pedido explícito do responsável. A matriz completa das três plataformas permanece configurada no workflow da Fase 1 para a única validação antes do beta.

Requisitos de portabilidade para todo o desenvolvimento restante:
- Usar os tipos e métodos de caminho da biblioteca padrão Rust, como Path, PathBuf, join e components. Não montar caminhos concatenando strings nem presumir que o separador é barra.
- Não presumir bits de permissão Unix, comportamento exclusivo de POSIX ou semântica de metadados específica de Unix.
- Não depender de parsing, expansão, aspas ou operadores de shell. Quando precisar iniciar um subprocesso, usar a API de processos com argumentos explícitos, sem presumir um shell.
- Manter comportamentos inevitavelmente específicos de sistema operacional estreitos e explícitos, com testes próprios. Esses requisitos orientam o desenvolvimento; não provam que Windows ou macOS já funcionam.

A auditoria do Muçarelo foi concluída e aprovou a Fase 1 no head de implementação `d0aa701`, considerando a revisão do código e a prova real do usuário no Linux. Na época do relatório da Fase 1, o head da branch era `3926e4985541ca348c14b2a8a5ea94cb009f2b8f`; os dois commits posteriores ao código auditado alteraram somente a documentação deste relatório. Nenhum workflow de CI foi disparado. O PR #2 foi integrado posteriormente, conforme registrado abaixo.

## Parecer da auditoria do Muçarelo

O Muçarelo revisou o head de implementação `d0aa701` junto com a prova local bem-sucedida do usuário no Linux e aprovou a Fase 1. O parecer confirmou que o escopo combinado foi respeitado, que a captura e as propriedades de segurança estavam no lugar, que os gatilhos automáticos da CI foram desativados e que o adiamento de Windows/macOS foi registrado corretamente. A Fase 1 está encerrada.

Uma observação não bloqueadora sobre dependências foi registrada para revisão posterior: naquele momento, `tempfile` era dependência de produção com justificativa identificada apenas parcialmente. Na Fase 5, seu uso foi rastreado a dois fluxos de runtime em produção e a dependência foi mantida; o footprint do `jsonschema` e o inventário resolvido de dependências/licenças também foram revisados. Consulte a [revisão de dependências da Fase 5](revisao-dependencias.md).

O head de código auditado foi `d0aa701`. Na finalização original deste relatório, o head da branch era `4bf9cfd3224355d0c579625b41f116edffa2ba56`. Na finalização original da Fase 1, todos os commits posteriores ao head de código auditado alteravam somente a documentação. Nenhum código do produto mudou depois da auditoria.

## Entregas no branch

- Template completo em `instance-template/`: README, AGENTS.md, .gitignore, estrutura de diretórios e oito modelos oficiais.
- Núcleo Rust: parser de frontmatter YAML, validação pelos schemas da Fase 0, UUID, datas UTC RFC3339, slug kebab-case, escrita com arquivo temporário no mesmo diretório, registry local e resolução de instâncias.
- Resolução de links Markdown relativos com número da linha de origem, verificação de traversal, canonicalização e bloqueio de symlink para fora da raiz.
- Comandos: `init`, `capture`, `project new`, `decision new`, `validate`, `doctor` básico e `instance register/list/use/current`.
- Testes unitários, golden, fixture válida/inválida e integração da CLI em diretório temporário. O E2E usa o binário instalado quando `ENGCRATE_TEST_INSTALLED_BIN` está definido.
- Documentação dos comandos em inglês e equivalente em português.
- Workflow CI com matriz Linux/macOS/Windows, configurado somente para execução manual.

## Arquivos adicionados ou alterados

- `Cargo.toml`
- `src/lib.rs`, `src/main.rs`
- `instance-template/**`
- `tests/golden.rs`, `tests/cli_e2e.rs`, `tests/golden/**`, `tests/fixtures/**`
- `.github/workflows/phase-1.yml`
- `docs/en/phase-1.md`, `docs/en/phase-1-report.md`
- `docs/pt-BR/comandos.md`, `docs/pt-BR/fase-1.md`
- Relatórios da Fase 0 atualizados para registrar a aprovação da auditoria e o merge.

## Como testar

Com Rust 1.88 ou superior, na raiz do repositório:

```sh
cargo fmt --all -- --check
cargo test --all-targets -- --nocapture
cargo build --release
cargo install --path . --root target/phase-1-install --force
./target/phase-1-install/bin/engcrate --help
```

No Windows, o binário instalado fica em `target/phase-1-install/bin/engcrate.exe`. Defina `ENGCRATE_TEST_INSTALLED_BIN` com esse caminho antes de `cargo test` para executar o E2E contra o binário instalado; sem isso, o teste usa o binário do Cargo.

O teste E2E cria uma instância e configuração temporárias isoladas. Ele percorre init, captura, criação de projeto, decisão, validação e comandos de registro/seleção sem tocar na configuração real do usuário.

## Resultados reais disponíveis

### Evidência Linux executada pelo usuário (Chromebook Debian, 23/12/2026)

- Head local testado: `d0aa701a12ca92cc689544acf38193fa49069669` (`phase-1-template-core`).
- `cargo fmt --all -- --check`: aprovado.
- `cargo install --path . --root target/phase-1-install --force`: aprovado; o Cargo concluiu o perfil release otimizado e instalou o executável `engcrate`.
- `ENGCRATE_TEST_INSTALLED_BIN="$PWD/target/phase-1-install/bin/engcrate" cargo test --all-targets -- --nocapture`: aprovado, **16 aprovados, 0 falhas**:
  - 10 testes unitários da biblioteca;
  - 3 testes E2E da CLI, incluindo o fluxo de usuário novo usando o binário instalado;
  - 3 testes golden/fixtures.
- O fluxo E2E de usuário novo passou por init, captura, criação de projeto, criação de decisão e validate. Também passaram a proteção contra destino não vazio e o fluxo de registro/listagem/seleção de instâncias.
- `scripts/validate_phase0.py`: aprovado com as dependências fixadas em `requirements-phase0.txt`; validou 8 fixtures Markdown, metadata da instância, registry e 2 links Markdown relativos.
- O binário instalado respondeu a `engcrate --help` e exibiu a interface de comandos documentada.
- `git diff --check`: aprovado. A árvore de trabalho local continha somente alterações de formatação do rustfmt em `src/lib.rs` e `src/main.rs`; o diff não continha mudanças semânticas no código.
- Na Fase 1, o Cargo gerou `Cargo.lock` localmente, ainda não versionado naquele branch. A evidência registra a resolução de dependências usada naquela execução local, não um lockfile versionado. O lockfile foi incluído em uma fase posterior.
- Nenhum workflow foi disparado. Esta é evidência Linux; não valida Windows nem macOS.

Resultados históricos de CI (mantidos como histórico; para Linux, o resultado local acima é mais recente):
- Run #119 (Ubuntu/Windows): rustfmt passou e os alvos Rust compilaram. Nove testes unitários passaram no Ubuntu e oito no Windows (o teste específico de symlink roda somente em Unix). No E2E, dois testes passaram e um falhou porque o teste escolheu o `.gitkeep` da inbox em vez de uma captura Markdown. O teste foi corrigido para filtrar arquivos `.md`.
- Run #119 não chegou ao build release, cargo install, aceitação do binário instalado nem à validação Python da Fase 0. o job macOS falhou sem logs.
- Run #148, já com suporte a editor, terminou como falha sem logs ou saída de etapas. O head atual não tem CI concluída.
- A suíte Linux completa, a instalação em perfil release e o smoke do binário instalado estão aprovados na evidência local acima. Não há aprovação de matriz nas três plataformas. A CI #23 da Fase 0 não comprova a Fase 1.
- As tentativas posteriores (#174 e #180) foram bloqueadas antes de qualquer runner iniciar. A anotação do GitHub informou falha em pagamentos recentes da conta ou problema no limite de gastos. Essas tentativas não produziram evidência de teste e não representam falha nem aprovação do código.
- Os dois workflows agora possuem somente workflow_dispatch; eventos de push e pull request não iniciam jobs. Nenhuma execução deve ocorrer sem pedido explícito do responsável.

## Critérios de aceite

- [x] Arquivos do template e oito modelos presentes no branch.
- [x] O usuário executou localmente no Linux o E2E de init/usuário novo; o teste conferiu a estrutura gerada, captura, projeto, decisão e validação.
- [x] Implementação do parser e validação contra schemas presente.
- [x] Parser e schemas aprovados na suíte local completa no Linux: unitários, E2E, golden e fixtures (16 testes).
- [x] Implementação de escrita temporária e persistência atômica presente.
- [x] O comportamento no-clobber está coberto pelo teste Linux `atomic_write_refuses_to_overwrite_user_content`; a implementação também usa temporário no mesmo diretório.
- [x] Geração de nomes kebab-case implementada.
- [x] Normalização de slugs em português e separadores estáveis passou na suíte Linux; o E2E confirmou nomes distintos para capturas repetidas.
- [x] Resolução de links confinada à raiz implementada.
- [x] Extração de links Markdown, rejeição de traversal, rejeição de caminho absoluto Windows e rejeição de symlink escapando da raiz passaram no Linux.
- [x] Todos os comandos solicitados estão no código.
- [x] Fluxo central de usuário novo aprovado de ponta a ponta na máquina Linux do usuário.
- [x] Testes unitários, golden, fixtures e E2E escritos.
- [x] Suíte local Linux completa aprovada: 10 unitários + 3 E2E + 3 golden/fixtures, 16 no total.
- [x] Documentação em inglês e pt-BR presente.
- [x] Matriz completa Linux/macOS/Windows mantida e os dois workflows configurados somente para execução manual.
- [adiado] Validação de Windows/macOS e execução única da matriz completa ficam para a etapa pré-beta, mediante pedido explícito. Isso não representa aprovação nessas plataformas.

## Dependências e justificativas

O MSRV declarado é Rust 1.88 porque a versão resolvida de `time 0.3.55` exige essa versão. A Fase 0 não definiu MSRV; o manifesto declara o piso real da dependência.

- `serde` e `serde_json`: estruturas tipadas e JSON, MIT OR Apache-2.0.
- `serde_yaml_ng 0.10.0`: parser YAML via Serde, MIT.
- `jsonschema` (restrição Cargo `0.63.1`, resolvida como `0.63.2` no lock gerado pela CI): validação Draft 2020-12, MIT; validação de formatos ativada e UUID conferido com a dependência `uuid`; recursos padrão desativados para não incluir resolução remota HTTP/arquivo.
- `uuid`: geração de UUID, MIT OR Apache-2.0.
- `time`: datas UTC RFC3339, MIT OR Apache-2.0.
- `tempfile`: temporários seguros e persistência atômica, MIT OR Apache-2.0.

Nenhuma dependência do spike FTS5 foi reutilizada. As licenças diretas são compatíveis com MIT. No encerramento da Fase 1, a auditoria das dependências transitivas ainda não havia sido gerada porque o `Cargo.lock` não estava commitado. Na Fase 5, o lockfile foi versionado e o inventário resolvido de pacotes/licenças foi gerado; consulte a [revisão de dependências da Fase 5](revisao-dependencias.md).

## Decisões e limitações

- Parser manual dos argumentos para evitar framework adicional; `--instance` deve vir antes do comando para não consumir texto da captura.
- Template é versionado no repositório e embutido no binário; init não depende de checkout no runtime.
- Validação cobre frontmatter e links relativos em inbox/, projects/, reference/ e archive/. README, AGENTS.md e modelos editáveis não exigem frontmatter.
- Destinos ausentes geram avisos; `--strict` promove avisos a erros.
- Sem TEXTO, a captura lê stdin redirecionado ou abre VISUAL/EDITOR quando stdin é terminal. O parser aceita argumentos entre aspas e inicia o editor sem shell.
- Parser de links cobre links inline e definições de referência comuns, não toda a gramática CommonMark nem extensões Obsidian.
- Lista de anexos permitidos e detecção de padrões de segredo não foram implementadas nesta fase.

## Riscos e limitações

- **Nota de reprodutibilidade das dependências:** No encerramento da Fase 1, `Cargo.lock` ainda não estava versionado naquele branch. A evidência local bem-sucedida usou o lockfile gerado no Chromebook. Essa lacuna histórica de reprodutibilidade foi resolvida em uma fase posterior com o versionamento do lockfile do aplicativo; a revisão de dependências da Fase 5 registra o inventário atual.
- **Acompanhamento não bloqueador de dependências (resolvido na Fase 5):** rastrear o uso de produção de `tempfile` e medir o footprint de `jsonschema`, conforme observação do Muçarelo. A Fase 5 concluiu ambas as revisões; consulte a [revisão de dependências](revisao-dependencias.md).
- **Risco multiplataforma assumido pelo responsável:** Windows e macOS permanecem sem validação nesta fase. Uma matriz completa das três plataformas foi adiada para uma etapa futura e exige pedido explícito. A ausência de CI não representa aprovação nessas plataformas.
- A base de desenvolvimento deve seguir os requisitos de portabilidade acima: APIs de caminho da biblioteca padrão, sem presumir separadores ou permissões Unix, sem presumir comportamento de shell e com adaptações específicas por plataforma estreitas.
- O parser de links Markdown cobre links inline comuns e definições de referência, não toda a gramática CommonMark nem todas as extensões do Obsidian.
- O validador concentra-se atualmente em schemas de frontmatter e links relativos. Allowlist de anexos e varredura de padrões de segredos não foram implementadas nesta fase.
- O comportamento multiplataforma da persistência atômica, dos caminhos do registro, do tratamento de caminhos, de symlinks e da inicialização de processos do editor permanece sem verificação. Esse risco foi aceito para a fase; a prova multiplataforma foi adiada.
- O parsing do comando do editor é intencionalmente um parser pequeno de aspas, não uma gramática completa de shell; expansões e operadores de shell não são suportados.
- Busca de produto com FTS5, MCP, importação/exportação, upgrade, embeddings, escrita por agentes, sincronização, gerenciador de tarefas e telemetria permanecem fora do escopo.
## Pull request

PR #2: https://github.com/marcelositr/engcrate/pull/2 — integrado à `main` em 23/12/2026; merge commit `b2e61736f7a91c6536bb2050d90cd39673acd499`.

O Muçarelo aprovou a Fase 1 no head de implementação `d0aa701`, com base na revisão do código e na prova real do usuário no Linux. A Fase 1 está encerrada. O cronograma original da matriz Windows/macOS pré-beta foi substituído pela ADR 0008. A Fase 2 prosseguiu posteriormente como etapa autorizada separadamente.

## Decisão de plataformas vigente (2026-12-24)

Este relatório histórico registra o cronograma de plataformas válido quando a fase foi concluída. A ADR 0008 substitui aquele cronograma: o beta privado atual é somente Linux. Windows e macOS continuam como alvos internos de longo prazo, e os requisitos de portabilidade permanecem obrigatórios, mas não existe promessa de suporte atual ou iminente aos usuários. A prova multiplataforma e os binários ficam adiados até o Marcelo aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. A matriz completa exige autorização explícita do dono.
