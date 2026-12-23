# Engcrate: visão geral

Engcrate é um segundo cérebro local para engenharia de software e projetos. Markdown e Git são a fonte da verdade. A CLI em Rust captura, organiza, pesquisa, importa, exporta e valida; um servidor MCP local, somente leitura via stdio, entrega contexto selecionado a clientes de IA. Obsidian é visualizador/editor opcional, não requisito.

Princípios: conteúdo em arquivos Markdown legíveis; índice SQLite FTS5 derivado e reconstruível; sincronização exclusivamente por Git, com commit manual; zero telemetria, serviço remoto, IA embutida ou chaves de API; uma instância ativa por execução; conteúdo de notas é dado não confiável.

**Captura:** o usuário digita somente o texto. A CLI deriva o título da primeira linha não vazia, gera UUID e datas UTC, cria o frontmatter e salva em `inbox/`. Não há classificação nem perguntas sobre projeto, coleção ou tags. O fluxo completo deve levar menos de um minuto.

**Instâncias:** cada raiz contém `.engcrate/instance.json`. O registro local fora do Git mantém UUIDs e caminhos absolutos. A instância ativa é resolvida por `--instance`, `ENGCRATE_INSTANCE`, marcador ancestral mais próximo e, por último, seleção padrão do registro. Uma execução nunca consulta várias instâncias. Os caminhos e schemas estão especificados em `especificacao.md`.

Tipos oficiais: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`. Estrutura: `inbox/`, `projects/<slug>/state.md`, `decisions/`, `notes/`, `reference/maps/`, `archive/`, `attachments/`, `templates/`, `AGENTS.md` e `README.md`. Nomes kebab-case ASCII; títulos no idioma do usuário; links Markdown relativos.

CLI implementada nas Fases 1 a 3: `init`, `capture`, `today`, `instance register/list/use/current`, `project new/status`, `decision new`, `note new`, `search`, `validate`, `index rebuild`, `doctor`, `export`, `import`, `upgrade`, `mcp`, `version`. MCP 1.0 é local, stdio, somente leitura e limitado à raiz da instância.

Fora da 1.0: gerenciador de tarefas, colaboração multiusuário, sincronização remota, HTTP público, embeddings, telemetria, criptografia, classificação automática e escrita por agentes. Linux, macOS e Windows desde beta. Software MIT; notas pertencem ao autor.

Pendências pré-beta: reservar `engcrate` no crates.io; verificar manualmente `engcrate.com.br` (RDAP do Registro.br bloqueou consulta automatizada com HTTP 403). A verificação fornecida pelo proprietário encontrou HTTP 404 no índice crates.io e no RDAP Verisign para `engcrate.com`.

## Estado da Fase 3

A implementação de busca FTS5 e a validação local Linux foram concluídas na branch `phase-3-search`, commit `5854672`. A fase aguarda auditoria independente e aprovação do Marcelo; ainda não foi integrada à `main`. Resultados e limitações estão no [relatório da Fase 3](fase-3.md).

## Cobertura da documentação em português

`especificacao.md` registra a visão geral e as decisões principais, mas não é tradução integral de todos os documentos normativos. A lista exata dos documentos ainda a traduzir e revisar antes do beta está em sua seção 19 e no relatório `fase-0.md`.
