# Engcrate: visão geral

Engcrate é um segundo cérebro local para engenharia de software e projetos. Markdown e Git são a fonte da verdade. A CLI em Rust captura, organiza, pesquisa e valida. A branch `phase-6-1.0` implementa importação Markdown/Obsidian e exportação independente em Markdown; a suíte local completa de testes, incluindo os casos hostis da Fase 6, foi executada no Linux. A linha de base `phase-6-1.0`, no commit `4ceb290`, passou na suíte Linux executada pelo responsável: 181 aprovados, 0 falhas e 1 ignorado. A auditoria final de código e documentação está isolada em `audit/final-code-docs`, derivada dessa linha de base; as correções adicionais de código ainda precisam de revalidação local. A documentação candidata bilíngue foi revisada e corrigida; o aceite final do responsável continua pendente. Upgrade/migração não está implementado, pois ainda não existe um formato de conteúdo mais novo. Um servidor MCP local, somente leitura via stdio, entrega contexto selecionado a clientes de IA. Obsidian é visualizador/editor opcional, não requisito.

Princípios: conteúdo em arquivos Markdown legíveis; índice SQLite FTS5 derivado e reconstruível; sincronização pelo Git, com commit manual; sem serviço hospedado pelo Engcrate, telemetria, IA embutida ou chaves de API; uma instância ativa por execução; conteúdo de notas é dado não confiável.

**Captura:** o usuário digita somente o texto. A CLI deriva o título da primeira linha não vazia, gera UUID e datas UTC, cria o frontmatter e salva em `inbox/`. Não há classificação nem perguntas sobre projeto, coleção ou tags. O fluxo completo deve levar menos de um minuto.

**Instâncias:** cada raiz contém `.engcrate/instance.json`. O registro local fora do Git mantém UUIDs e caminhos absolutos. A instância ativa é resolvida por `--instance`, `ENGCRATE_INSTANCE`, marcador ancestral mais próximo e, por último, seleção padrão do registro. Uma execução nunca consulta várias instâncias. Os caminhos e schemas estão especificados em `especificacao.md`.

Tipos oficiais: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`. Estrutura: `inbox/`, `projects/<slug>/state.md`, `decisions/`, `projects/<slug>/notes/`, `reference/maps/`, `archive/`, `attachments/`, `templates/`, `AGENTS.md` e `README.md`. Nomes kebab-case ASCII; títulos no idioma do usuário; links Markdown relativos.

CLI integrada à `main`: `init`, `capture`, `today`, `instance register/recover/list/use/current`, `project new/status`, `decision new`, `note new`, `search`, `validate`, `index rebuild`, `doctor`, `mcp` e `version`. Na candidata da Fase 6, também estão implementados `import`, `import recover` e `export`. As correções da auditoria final estão em `audit/final-code-docs`; nada disso foi integrado à `main` e a branch de auditoria aguarda revalidação local e aceite do dono. `upgrade` não está implementado. O MCP é local, stdio, somente leitura e limitado à raiz da instância.

Fora da 1.0: gerenciador de tarefas, colaboração multiusuário, serviço próprio de sincronização remota/hospedada, HTTP público, embeddings, telemetria, criptografia, classificação automática e escrita por agentes. A sincronização manual por Git continua sendo o mecanismo previsto. O beta privado atual é somente Linux. Não há promessa pública de suporte a Windows ou macOS. Software MIT; notas pertencem ao autor.

Pré-requisitos de uma eventual distribuição pública: reservar `engcrate` no crates.io e verificar manualmente `engcrate.com.br` (RDAP do Registro.br bloqueou consulta automatizada com HTTP 403). A verificação fornecida pelo proprietário encontrou HTTP 404 no índice crates.io e no RDAP Verisign para `engcrate.com`. Essas ações não fazem parte do beta privado Linux.

## Políticas do projeto

- [Como contribuir](../../CONTRIBUTING.md)
- [Código de conduta](../../CODE_OF_CONDUCT.md)
- [Segurança](../../SECURITY.md)
- [Suporte](../../SUPPORT.md)

## Changelog e instalação

- [Histórico de versões](../../CHANGELOG.pt-BR.md)
- [Instalação Linux](instalacao-linux.md)
- [Primeiro uso](primeiro-uso.md)
- [Fluxo Git de uma instância](fluxo-git.md)
- [Revisão de dependências](revisao-dependencias.md)

## Relatórios das fases

- [Relatório da Fase 0](fase-0.md)
- [Relatório da Fase 1](fase-1.md)
- [Relatório da Fase 2](fase-2.md)
- [Relatório da Fase 3](fase-3.md)
- [Relatório da Fase 4](fase-4.md)
- [Relatório da Fase 5: beta privado Linux](fase-5.md)
- [Relatório candidato da Fase 6](fase-6.md)

## Estado das fases

As Fases 0 a 4 estão aprovadas e integradas à `main`. A Fase 3 entrou pelo PR #5, merge commit `3d15fb310316a5c80653df12830c8ea4879e98cc`. Resultados e limitações estão no [relatório da Fase 3](fase-3.md). A Fase 4 entrou pelo PR #6, merge commit `b1d59142af6af05c0a5d95c26ea6cd53d6b510b1`. O servidor MCP local via stdio expõe exatamente oito ferramentas somente leitura. Consulte o [contrato MCP em português](mcp.md), a [versão em inglês](../en/mcp.md) e o [relatório da Fase 4](fase-4.md). A CI continua pausada por decisão do Marcelo.

**Estado da versão integrada: beta privado Linux (Fase 5), versão `0.2.0-beta.1`.** O repositório permanece privado. A implementação da Fase 6 está na candidata `phase-6-1.0`, com correções adicionais em `audit/final-code-docs`, ainda não integradas à `main` nem incluídas no beta atual. Consulte o [guia de instalação Linux](instalacao-linux.md) para instalar a partir do Git privado ou de um checkout local. Linux é a única plataforma oferecida e validada nesta etapa. Windows e macOS continuam como intenção interna de portabilidade, não como promessa de suporte. A prova multiplataforma e os binários dessas plataformas ficam para depois do uso real aprovado pelo dono e da futura decisão de tornar o repositório público. O código deve permanecer portável desde já, sem pressupostos Unix-only. Consulte a [ADR 0008](../en/adr/0008-linux-first-private-beta.md).

## Cobertura da documentação em português

A documentação normativa possui equivalentes em português:
- [Formato](formato.md)
- [Comandos](comandos.md)
- [Contrato MCP](contrato-mcp.md)
- [Compatibilidade](compatibilidade.md)
- [Modelo de ameaças](modelo-de-ameacas.md)
- [24 decisões de produto e ADRs 0001 a 0011](decisoes.md)
- [ADR 0011: atualização de dependências da candidata 1.0](adr/0011-atualizacao-dependencias-1.0.md)
- [Relatório da Fase 0](fase-0.md)

As 24 decisões de produto foram aprovadas em 2026-12-23 e registradas em [decisoes.md](decisoes.md). A ADR 0010, aprovada em 2026-12-25, formaliza a política de anexos.

A ADR 0009 foi aprovada em 2026-12-25 e implementada na Fase 5. A recuperação do registro corrompido passou nos testes unitários e E2E locais Linux; o primeiro uso guiado também validou o fluxo de CLI e MCP.

O relatório da Fase 5 registra a preparação do beta privado Linux, a captura interativa e a integração MCP testada com cliente externo. A fase permanece aguardando a avaliação de uso diário e aprovação explícita do dono.

A revisão cruzada técnica EN/PT-BR da Fase 5 cobriu os contratos normativos e ADRs 0001–0010. A auditoria final da candidata 1.0 acrescenta a ADR 0011, atualiza as dependências e corrige o estado de importação/exportação, validação de anexos e evidências de testes. A revalidação local dessas correções permanece pendente. Foram corrigidas divergências na descrição do comando `init`, na garantia exata de recuperação do registro e na tradução dos riscos históricos da Fase 1. A especificação em português permanece explicitamente um resumo, não uma tradução integral; os contratos normativos individuais possuem equivalentes em português. A nota curta `docs/en/phase-1.md` não possui arquivo traduzido separado; seu conteúdo operacional está coberto pelo relatório da Fase 1 e pelo contrato de comandos.
