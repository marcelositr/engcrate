# Engcrate: visão geral (equivalente em português)

Engcrate é um segundo cérebro local para engenharia de software e projetos. Markdown e Git são a fonte da verdade. A CLI em Rust captura, organiza, pesquisa, importa, exporta e valida; um servidor MCP local, somente leitura via stdio, entrega contexto selecionado a clientes de IA. Obsidian é visualizador/editor opcional, não requisito.

Princípios: conteúdo em arquivos Markdown legíveis; índice SQLite FTS5 derivado e reconstruível; sincronização exclusivamente por Git, com commit manual; zero telemetria, serviço remoto, IA embutida ou chaves de API; uma instância ativa por execução; conteúdo de notas é dado não confiável.

Tipos oficiais: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`. Estrutura: `inbox/`, `projects/<slug>/state.md`, `decisions/`, `notes/`, `reference/maps/`, `archive/`, `attachments/`, `templates/`, `AGENTS.md` e `README.md`. Nomes kebab-case ASCII; títulos no idioma do usuário; links Markdown relativos.

CLI prevista: `init`, `capture`, `today`, `project new/status`, `decision new`, `note new`, `search`, `validate`, `index rebuild`, `doctor`, `export`, `import`, `upgrade`, `mcp`, `version`. MCP 1.0 é local, stdio, somente leitura e limitado à raiz da instância.

Fora da 1.0: gerenciador de tarefas, colaboração multiusuário, sincronização remota, HTTP público, embeddings, telemetria, criptografia, classificação automática e escrita por agentes. Linux, macOS e Windows desde beta. Software MIT; notas pertencem ao autor.

Pendências pré-beta: reservar `engcrate` no crates.io; verificar manualmente `engcrate.com.br` (RDAP do Registro.br bloqueou consulta automatizada com HTTP 403). A verificação fornecida pelo proprietário encontrou HTTP 404 no índice crates.io e no RDAP Verisign para `engcrate.com`.


A especificação completa em português está em [especificacao.md](especificacao.md). Ela acompanha a especificação normativa em inglês e cobre formato, CLI, MCP, compatibilidade e segurança.
