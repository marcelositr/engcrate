# Relatório da Fase 2 — CLI completa e validação

**Estado: APROVADA PELO MUÇARELO; SUÍTE LOCAL NO LINUX APROVADA; FASE 2 ENCERRADA.** Integrada à `main` pelo PR #4, merge commit `534d2e8c0cb8f7680c14a6c12c0f207957ccdf53`.

Branch da implementação: `fix/phase-2-write-confinement-final`  
Commit de correção auditado: `c8b13e7` — `Fix Phase 2 portability checks and tests`  
Registro: 23/12/2026

Este relatório substitui a versão preliminar anterior à prova local. As contagens abaixo são resultados reais fornecidos pelo usuário no Linux, não um inventário de testes apenas escritos.

## Entregáveis

### Comandos da CLI

A Fase 2 completou os comandos restantes da CLI sem introduzir índice de busca de produto:

- `today [--json]`: lê capturas e estado dos projetos diretamente dos arquivos Markdown. As capturas são ordenadas da mais recente para a mais antiga; o comando não cria nem consulta índice.
- `project status <slug> [--json]`: lê `state.md`, confere o registro do projeto e não modifica o arquivo.
- `note new <projeto> <slug>`: lê Markdown de stdin ou do editor configurado, deriva o título da primeira linha não vazia, gera o frontmatter e não sobrescreve uma nota existente.
- `doctor [--json]`: informa resolução da instância, estado do registro, entradas ausentes ou inválidas, problemas nas pastas obrigatórias e correções sugeridas.
- `version [--json]`: informa as versões do produto e do formato de conteúdo. A versão do schema do índice permanece JSON `null` até a criação do índice na Fase 3.

Os comandos da Fase 1 continuam disponíveis: `init`, `capture`, `instance register/list/use/current`, `project new`, `decision new` e `validate`.

### Saída e validação

- Saída humana e contratos `--json` estáveis estão documentados para comandos de leitura e validação, incluindo envelopes de erro parseáveis e diagnósticos acionáveis.
- A validação cobre schemas e campos obrigatórios, consistência entre tipo e localização, identidade do projeto, caminhos estáveis em kebab-case minúsculo, contenção de links relativos, caminhos reservados, localização/nomes de anexos, traversal e escapes por symlink.
- A varredura de segredos é heurística. Os diagnósticos mostram somente caminho, linha e categoria; os valores encontrados nunca são impressos.
- Destinos relativos ausentes e possíveis segredos são avisos por padrão; `--strict` promove avisos a erros.

### Confinamento de escrita e symlinks

A branch de correção endureceu todos os caminhos de escrita da Fase 2 cobertos pelo contrato de diretórios gerenciados:

- `capture` valida `inbox/` antes de gravar.
- `project new` valida `projects/`, monta o projeto completo em um diretório temporário de staging dentro dessa raiz e publica o resultado com rename no mesmo filesystem, evitando expor um projeto parcialmente criado.
- `decision new` valida tanto o diretório do projeto quanto o diretório `decisions/`.
- `note new` valida o diretório do projeto e o diretório `notes/` antes de gravar.
- Symlinks preexistentes nos caminhos gerenciados de escrita são recusados; os testes confirmam que os diretórios externos não recebem arquivos.

A classificação de caminhos absolutos do Windows também foi corrigida: caminhos com letra de drive e caminhos UNC são identificados antes da rejeição genérica de separadores com barra invertida. Assim, o diagnóstico classifica esses caminhos corretamente mesmo no Linux.

Essas verificações protegem contra symlinks preexistentes e escapes de caminho. Elas **não** eliminam toda corrida time-of-check/time-of-use caso outro processo substitua um diretório entre a validação e a escrita. A eliminação completa exigiria uma estratégia de filesystem mais forte, baseada em handles e operações relativas, e permanece como limitação conhecida.

## Evidência local no Linux

O usuário executou a suíte local final no Linux. O resultado exato de `cargo test --all-targets -- --nocapture` foi:

| Grupo de testes | Passaram | Falharam |
|---|---:|---:|
| Unitários | 13 | 0 |
| CLI end-to-end | 14 | 0 |
| Golden e fixtures | 4 | 0 |
| Teste de confinamento de escrita com symlinks | 1 | 0 |
| **Total** | **32** | **0** |

Verificações adicionais registradas:

- `cargo test --test write_confinement -- --nocapture`: 1 passou, 0 falhou.
- `cargo fmt --all -- --check`: passou na árvore local final.
- `git diff --check` e a verificação do diff staged: passaram.
- `cargo build --release`: passou anteriormente durante o ciclo de validação local. Não foi repetido após a última correção localizada de classificação de caminhos Windows e dos fixtures de teste; a árvore final foi compilada e exercitada pela suíte completa.

Este relatório não afirma que houve teste do binário instalado nem prova de instalação. Nenhum workflow de CI foi executado.

## Decisões

- Para `today`, um projeto é ativo quando possui um `state.md` regular e válido em `projects/<slug>/`; projetos arquivados ficam de fora. As capturas são lidas diretamente dos arquivos e não há limite arbitrário de resultados.
- Notas de projeto recebem frontmatter e título automaticamente; uma nota existente nunca é sobrescrita.
- Nenhuma allowlist de extensões nem tamanho máximo de anexos foi inventado. O contrato da Fase 0 exige ADR antes de escolher esses padrões; a decisão continua indefinida e fora do beta privado Linux atual; uma ADR será necessária antes de implementar suporte a anexos em uma fase futura.
- Nenhuma dependência de runtime nova foi adicionada na Fase 2. `Cargo.lock` foi versionado para registrar a árvore de dependências resolvida; `Cargo.toml` não mudou.
- O uso de `tempfile` em produção e o footprint de `jsonschema` foram revisados durante a Fase 5; consulte a [revisão de dependências](revisao-dependencias.md).

## Riscos e prova adiada

- A varredura de segredos é heurística e pode produzir falsos positivos ou deixar passar formatos não suportados. Não substitui um gerenciador de segredos.
- O parser de links Markdown cobre os formatos inline e de referência comuns ao projeto, não toda a gramática CommonMark.
- O confinamento de escrita fecha os caminhos de symlink preexistentes cobertos pelos testes, mas permanece a corrida TOCTOU descrita acima.
- O teste específico de confinamento com symlinks usa comportamento de filesystem Unix. A prova local é somente no Linux.
- A validação de Windows e macOS foi inicialmente programada para antes do beta, mas depois foi substituída pela ADR 0008: a prova fica adiada até depois de o responsável aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. A aprovação atual não equivale à aprovação multiplataforma.

## Fora do escopo

Busca, índice FTS5 de produto e `index rebuild` (Fase 3); MCP (Fase 4); importação/exportação; upgrade; embeddings; escrita por agentes; sincronização própria; gerenciador de tarefas; telemetria; e qualquer funcionalidade não listada no escopo aprovado da Fase 2.

## CI e limite entre fases

A CI do GitHub Actions continua pausada por decisão do Marcelo. Os workflows do repositório permanecem exclusivamente manuais (`workflow_dispatch`); nenhum workflow foi disparado durante este trabalho ou sua integração.

**No encerramento da Fase 2, a Fase 3 ainda não havia começado e dependia de autorização explícita e separada do Marcelo. A Fase 3 prosseguiu posteriormente sob essa autorização e foi integrada pelo PR #5.**

## Decisão de plataformas vigente (2026-12-24)

Este relatório histórico registra o cronograma de plataformas válido quando a fase foi concluída. A ADR 0008 substitui aquele cronograma: o beta privado atual é somente Linux. Windows e macOS continuam como alvos internos de longo prazo, e os requisitos de portabilidade permanecem obrigatórios, mas não existe promessa de suporte atual ou iminente aos usuários. A prova multiplataforma e os binários ficam adiados até o Marcelo aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. A matriz completa exige autorização explícita do dono.
