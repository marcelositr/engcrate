# Fase 1 — template e núcleo

**Estado: NÃO PRONTA PARA AUDITORIA.**

O código, o template, a documentação e os testes foram adicionados à branch `phase-1-template-core`. Há evidência parcial de testes Rust na execução #119, mas a suíte E2E falhou e o head atual não tem CI concluída. Não fazer merge do PR #2.

## Entregas no branch

- Template completo em `instance-template/`: README, AGENTS.md, .gitignore, estrutura de diretórios e oito modelos oficiais.
- Núcleo Rust: parser de frontmatter YAML, validação pelos schemas da Fase 0, UUID, datas UTC RFC3339, slug kebab-case, escrita com arquivo temporário no mesmo diretório, registry local e resolução de instâncias.
- Resolução de links Markdown relativos com número da linha de origem, verificação de traversal, canonicalização e bloqueio de symlink para fora da raiz.
- Comandos: `init`, `capture`, `project new`, `decision new`, `validate`, `doctor` básico e `instance register/list/use/current`.
- Testes unitários, golden, fixture válida/inválida e integração da CLI em diretório temporário. O E2E usa o binário instalado quando `ENGCRATE_TEST_INSTALLED_BIN` está definido.
- Documentação dos comandos em inglês e equivalente em português.
- Workflow CI para Linux, macOS e Windows.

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

- Testes locais: não executados. O ambiente de execução usado aqui não possui `rustc` nem `cargo`.
- Run #119 (Ubuntu/Windows): rustfmt passou e os alvos Rust compilaram. Nove testes unitários passaram no Ubuntu e oito no Windows (o teste específico de symlink roda somente em Unix). No E2E, dois testes passaram e um falhou porque o teste escolheu o `.gitkeep` da inbox em vez de uma captura Markdown. O teste foi corrigido para filtrar arquivos `.md`.
- Run #119 não chegou ao build release, cargo install, aceitação do binário instalado nem à validação Python da Fase 0. o job macOS falhou sem logs.
- Run #148, já com suporte a editor, terminou como falha sem logs ou saída de etapas. O head atual não tem CI concluída.
- Portanto, não há suíte completa aprovada, resultado de instalação ou matriz verde nas três plataformas. A CI #23 da Fase 0 não comprova a Fase 1.

## Critérios de aceite

- [x] Arquivos do template e oito modelos presentes no branch.
- [ ] Execução de init conferida nas três plataformas.
- [x] Implementação do parser e validação contra schemas presente.
- [ ] Parser e schemas compilados e aprovados nos testes.
- [x] Implementação de escrita temporária e persistência atômica presente.
- [ ] Comportamento de escrita conferido nas três plataformas.
- [x] Geração de nomes kebab-case implementada.
- [ ] Colisões e nomes conferidos por testes executados.
- [x] Resolução de links confinada à raiz implementada.
- [ ] Testes de links executados nas três plataformas.
- [x] Todos os comandos solicitados estão no código.
- [ ] Fluxo central de usuário novo passou em Linux, macOS e Windows.
- [x] Testes unitários, golden, fixtures e E2E escritos.
- [ ] Suíte de testes executada com sucesso.
- [x] Documentação em inglês e pt-BR presente.
- [x] Workflow CI multiplataforma configurado.
- [ ] CI verde nos três sistemas.

## Dependências e justificativas

O MSRV declarado é Rust 1.88 porque a versão resolvida de `time 0.3.55` exige essa versão. A Fase 0 não definiu MSRV; o manifesto declara o piso real da dependência.

- `serde` e `serde_json`: estruturas tipadas e JSON, MIT OR Apache-2.0.
- `serde_yaml_ng 0.10.0`: parser YAML via Serde, MIT.
- `jsonschema` (restrição Cargo `0.63.1`, resolvida como `0.63.2` no lock gerado pela CI): validação Draft 2020-12, MIT; validação de formatos ativada e UUID conferido com a dependência `uuid`; recursos padrão desativados para não incluir resolução remota HTTP/arquivo.
- `uuid`: geração de UUID, MIT OR Apache-2.0.
- `time`: datas UTC RFC3339, MIT OR Apache-2.0.
- `tempfile`: temporários seguros e persistência atômica, MIT OR Apache-2.0.

Nenhuma dependência do spike FTS5 foi reutilizada. As licenças diretas são compatíveis com MIT. A auditoria das dependências transitivas ainda não foi gerada porque o `Cargo.lock` ainda não foi commitado no branch.

## Decisões e limitações

- Parser manual dos argumentos para evitar framework adicional; `--instance` deve vir antes do comando para não consumir texto da captura.
- Template é versionado no repositório e embutido no binário; init não depende de checkout no runtime.
- Validação cobre frontmatter e links relativos em inbox/, projects/, reference/ e archive/. README, AGENTS.md e modelos editáveis não exigem frontmatter.
- Destinos ausentes geram avisos; `--strict` promove avisos a erros.
- Sem TEXTO, a captura lê stdin redirecionado ou abre VISUAL/EDITOR quando stdin é terminal. O parser aceita argumentos entre aspas e inicia o editor sem shell.
- Parser de links cobre links inline e definições de referência comuns, não toda a gramática CommonMark nem extensões Obsidian.
- Lista de anexos permitidos e detecção de padrões de segredo não foram implementadas nesta fase.

## Riscos bloqueadores

1. Não há build/teste completo nem CI concluída no head atual. A execução #119 compilou os alvos e passou parcialmente, mas a suíte E2E falhou.
2. Falta versionar o `Cargo.lock` gerado pela CI.
3. Comportamento multiplataforma de escrita atômica, registry, caminhos e editor ainda não foi verificado.
4. `Cargo.lock` foi gerado em artefato da CI #119, mas ainda não está versionado no branch.

PR #2 permanece em rascunho: https://github.com/marcelositr/engcrate/pull/2

A auditoria do Muçarelo deve ocorrer somente depois de obter evidência real das três plataformas. A Fase 2 não foi iniciada.
