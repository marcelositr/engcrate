# Fase 1 — template e núcleo

**Estado: NÃO PRONTA PARA AUDITORIA.**

**Decisão sobre validação multiplataforma (decisão do responsável, 23/12/2026):** a prova de Windows e macOS foi adiada intencionalmente até o fim do ciclo de desenvolvimento, antes do beta, quando será executada uma única matriz completa Linux/macOS/Windows, somente após pedido explícito. A auditoria da Fase 1 será baseada na revisão do código, nos testes escritos e na prova real de execução local em Linux feita pelo usuário. Essa prova Linux ainda não está registrada neste relatório. A ausência de uma execução de CI **não** representa aprovação em Linux, Windows, macOS ou nas três plataformas. Windows/macOS continuam sem validação; esse risco foi assumido expressamente pelo responsável, sem alegação de compatibilidade comprovada.

Os dois workflows do repositório agora são exclusivamente manuais (workflow_dispatch): os gatilhos de push, pull request e outros disparos automáticos foram removidos. Nenhum workflow deve ser disparado sem pedido explícito do responsável. A matriz completa das três plataformas permanece configurada no workflow da Fase 1 para a única validação antes do beta.

Requisitos de portabilidade para todo o desenvolvimento restante:
- Usar os tipos e métodos de caminho da biblioteca padrão Rust, como Path, PathBuf, join e components. Não montar caminhos concatenando strings nem presumir que o separador é barra.
- Não presumir bits de permissão Unix, comportamento exclusivo de POSIX ou semântica de metadados específica de Unix.
- Não depender de parsing, expansão, aspas ou operadores de shell. Quando precisar iniciar um subprocesso, usar a API de processos com argumentos explícitos, sem presumir um shell.
- Manter comportamentos inevitavelmente específicos de sistema operacional estreitos e explícitos, com testes próprios. Esses requisitos orientam o desenvolvimento; não provam que Windows ou macOS já funcionam.

O código, o template, a documentação e os testes foram adicionados à branch `phase-1-template-core`. Há evidência parcial de testes Rust na execução #119, mas a suíte E2E falhou e o head atual não tem CI concluída. Não fazer merge do PR #2.

## Entregas no branch

- Template completo em `instance-template/`: README, AGENTS.md, .gitignore, estrutura de diretórios e oito modelos oficiais.
- Núcleo Rust: parser de frontmatter YAML, validação pelos schemas da Fase 0, UUID, datas UTC RFC3339, slug kebab-case, escrita com arquivo temporário no mesmo diretório, registry local e resolução de instâncias.
- Resolução de links Markdown relativos com número da linha de origem, verificação de traversal, canonicalização e bloqueio de symlink para fora da raiz.
- Comandos: `init`, `capture`, `project new`, `decision new`, `validate`, `doctor` básico e `instance register/list/use/current`.
- Testes unitários, golden, fixture válida/inválida e integração da CLI em diretório temporário. O E2E usa o binário instalado quando `ENGCRATE_TEST_INSTALLED_BIN` está definido.
- Documentação dos comandos em inglês e equivalente em português.
- Workflow CI com matriz Linux/macOS/Windows, configurado somente para execução manual.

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
- As tentativas posteriores (#174 e #180) foram bloqueadas antes de qualquer runner iniciar. A anotação do GitHub informou falha em pagamentos recentes da conta ou problema no limite de gastos. Essas tentativas não produziram evidência de teste e não representam falha nem aprovação do código.
- Os dois workflows agora possuem somente workflow_dispatch; eventos de push e pull request não iniciam jobs. Nenhuma execução deve ocorrer sem pedido explícito do responsável.

## Critérios de aceite

- [x] Arquivos do template e oito modelos presentes no branch.
- [ ] Usuário executou e conferiu init localmente no Linux; prova pendente de registro.
- [x] Implementação do parser e validação contra schemas presente.
- [ ] Parser e schemas aprovados na suíte completa no Linux; a execução #119 é parcial porque o E2E falhou.
- [x] Implementação de escrita temporária e persistência atômica presente.
- [ ] Comportamento de escrita atômica e sem sobrescrita coberto por testes aprovados no Linux; prova pendente.
- [x] Geração de nomes kebab-case implementada.
- [ ] Colisões e nomes cobertos por testes aprovados no Linux; prova pendente.
- [x] Resolução de links confinada à raiz implementada.
- [ ] Testes de links aprovados no Linux; prova pendente.
- [x] Todos os comandos solicitados estão no código.
- [ ] Fluxo central de usuário novo aprovado de ponta a ponta no Linux; prova pendente.
- [x] Testes unitários, golden, fixtures e E2E escritos.
- [ ] Suíte completa executada e aprovada no Linux; por enquanto há somente sucesso parcial na execução #119.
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

Nenhuma dependência do spike FTS5 foi reutilizada. As licenças diretas são compatíveis com MIT. A auditoria das dependências transitivas ainda não foi gerada porque o `Cargo.lock` ainda não foi commitado no branch.

## Decisões e limitações

- Parser manual dos argumentos para evitar framework adicional; `--instance` deve vir antes do comando para não consumir texto da captura.
- Template é versionado no repositório e embutido no binário; init não depende de checkout no runtime.
- Validação cobre frontmatter e links relativos em inbox/, projects/, reference/ e archive/. README, AGENTS.md e modelos editáveis não exigem frontmatter.
- Destinos ausentes geram avisos; `--strict` promove avisos a erros.
- Sem TEXTO, a captura lê stdin redirecionado ou abre VISUAL/EDITOR quando stdin é terminal. O parser aceita argumentos entre aspas e inicia o editor sem shell.
- Parser de links cobre links inline e definições de referência comuns, não toda a gramática CommonMark nem extensões Obsidian.
- Lista de anexos permitidos e detecção de padrões de segredo não foram implementadas nesta fase.

## Riscos e limitações

1. **Bloqueio para a auditoria da Fase 1:** ainda não há evidência registrada da suíte completa, build e instalação no Linux, nem a prova real do usuário. O Cargo.lock também não está versionado. O artefato da execução #119 contém uma cópia gerada, mas ela não foi commitada. A auditoria continua pendente até que a evidência Linux seja apresentada e revisada.
2. **Risco multiplataforma assumido pelo responsável:** Windows e macOS não serão validados durante esta fase. Uma única matriz completa das três plataformas ocorrerá antes do beta, mediante pedido explícito. Ausência de CI não significa aprovação nesses sistemas.
3. Persistem sem verificação multiplataforma as diferenças de escrita atômica, diretórios do registry, caminhos, symlinks e inicialização do editor. O risco foi aceito para a fase atual, e a matriz foi adiada para a etapa pré-beta.
4. O desenvolvimento restante deve seguir os requisitos de portabilidade definidos no início deste relatório: APIs de caminho da biblioteca padrão, nenhuma suposição de separador ou permissão Unix, nenhum comportamento de shell presumido e adaptações específicas por sistema operacional estreitas e testadas.

PR #2 permanece em rascunho: https://github.com/marcelositr/engcrate/pull/2

A auditoria do Muçarelo da Fase 1 será baseada na revisão do código, nos testes escritos e na prova real do usuário no Linux. A evidência de Windows/macOS fica explicitamente adiada para uma única matriz completa antes do beta. A Fase 2 não foi iniciada.
