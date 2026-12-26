# Engcrate: visão geral

Engcrate é um segundo cérebro local para engenharia de software e projetos. Markdown e Git são a fonte da verdade. A CLI em Rust captura, organiza, pesquisa e valida. A Fase 6 foi integrada à `main` pelo PR #8, merge commit `08306e6120d4875533ad9ec1099e9c6a17ed832b`. A candidata 1.0.0 inclui importação Markdown/Obsidian, exportação independente em Markdown e recuperação roll-forward com journal versão 2. A suíte local completa passou no Linux: 194 aprovados, 0 falhas e 1 ignorado; o build Release também passou. A auditoria independente aprovou o merge. Nenhum release, tag ou publicação foi feito. Upgrade/migração não está implementado, pois ainda não existe um formato de conteúdo mais novo. Um servidor MCP local, somente leitura via stdio, entrega contexto selecionado a clientes de IA. Obsidian é visualizador/editor opcional, não requisito.

Princípios: conteúdo em arquivos Markdown legíveis; índice SQLite FTS5 derivado e reconstruível; sincronização pelo Git, com commit manual; sem serviço hospedado pelo Engcrate, telemetria, IA embutida ou chaves de API; uma instância ativa por execução; conteúdo de notas é dado não confiável.

**Captura:** o usuário digita somente o texto. A CLI deriva o título da primeira linha não vazia, gera UUID e datas UTC, cria o frontmatter e salva em `inbox/`. Não há classificação nem perguntas sobre projeto, coleção ou tags. O fluxo completo deve levar menos de um minuto.

**Instâncias:** cada raiz contém `.engcrate/instance.json`. O registro local fora do Git mantém UUIDs e caminhos absolutos. A instância ativa é resolvida por `--instance`, `ENGCRATE_INSTANCE`, marcador ancestral mais próximo e, por último, seleção padrão do registro. Uma execução nunca consulta várias instâncias. Os caminhos e schemas estão especificados em `especificacao.md`.

Tipos oficiais: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`. Estrutura: `inbox/`, `projects/<slug>/state.md`, `decisions/`, `projects/<slug>/notes/`, `reference/maps/`, `archive/`, `attachments/`, `templates/`, `AGENTS.md` e `README.md`. Nomes kebab-case ASCII; títulos no idioma do usuário; links Markdown relativos.

CLI integrada à `main`: `init`, `capture`, `today`, `instance register/recover/list/use/current`, `project new/status`, `decision new`, `note new`, `search`, `validate`, `index rebuild`, `doctor`, `mcp`, `version`, `import`, `import recover` e `export`. A recuperação de importação executa roll-forward idempotente, verificando tamanho e SHA-256 dos payloads. `upgrade` não está implementado. O MCP é local, stdio, somente leitura e limitado à raiz da instância.

Fora da 1.0: gerenciador de tarefas, colaboração multiusuário, serviço próprio de sincronização remota/hospedada, HTTP público, embeddings, telemetria, criptografia, classificação automática e escrita por agentes. A sincronização manual por Git continua sendo o mecanismo previsto. A candidata 1.0.0 ainda não foi lançada e é validada somente no Linux. Não há promessa pública de suporte a Windows ou macOS. Software MIT; notas pertencem ao autor.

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
- [Páginas man Unix e instalação](paginas-man.md)

## Relatórios das fases

- [Relatório da Fase 0](fase-0.md)
- [Relatório da Fase 1](fase-1.md)
- [Relatório da Fase 2](fase-2.md)
- [Relatório da Fase 3](fase-3.md)
- [Relatório da Fase 4](fase-4.md)
- [Relatório da Fase 5: beta privado Linux](fase-5.md)
- [Relatório candidato da Fase 6](fase-6.md)

## Estado das fases

As Fases 0 a 6 estão aprovadas e integradas à `main`. A Fase 3 entrou pelo PR #5, merge commit `3d15fb310316a5c80653df12830c8ea4879e98cc`. Resultados e limitações estão no [relatório da Fase 3](fase-3.md). A Fase 4 entrou pelo PR #6, merge commit `b1d59142af6af05c0a5d95c26ea6cd53d6b510b1`. A Fase 6 entrou pelo PR #8, merge commit `08306e6120d4875533ad9ec1099e9c6a17ed832b`. O servidor MCP local via stdio expõe exatamente oito ferramentas somente leitura. Consulte o [contrato MCP em português](mcp.md), a [versão em inglês](../en/mcp.md) e o [relatório da Fase 4](fase-4.md). A CI continua pausada por decisão do Marcelo.

**Estado atual: candidata privada 1.0.0, ainda não lançada.** O repositório permanece privado. A Fase 6 está integrada à `main`; as páginas man estão em desenvolvimento separado na branch `docs/man-pages` e ainda não foram integradas. Consulte o [guia de instalação Linux](instalacao-linux.md) para instalar a partir do Git privado ou de um checkout local. Linux é a única plataforma oferecida e validada nesta etapa. Windows e macOS continuam como intenção interna de portabilidade, não como promessa de suporte. A prova multiplataforma e os binários dessas plataformas ficam para depois do uso real aprovado pelo dono e da futura decisão de tornar o repositório público. O código deve permanecer portável desde já, sem pressupostos Unix-only. Consulte a [ADR 0008](../en/adr/0008-linux-first-private-beta.md).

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

A revisão cruzada técnica EN/PT-BR cobriu os contratos normativos e ADRs 0001–0011. A auditoria final da candidata 1.0 foi concluída e aprovada para merge. A atualização `docs/man-pages` acrescenta 12 páginas de manual Unix em inglês e português e integração de instalação pelo Makefile. As páginas passaram pela verificação `make check-man`, renderização com `man` e teste de instalação em diretório temporário no Linux. Foram corrigidas divergências na descrição do comando `init`, na garantia exata de recuperação do registro e na tradução dos riscos históricos da Fase 1. A especificação em português permanece explicitamente um resumo, não uma tradução integral; os contratos normativos individuais possuem equivalentes em português. A nota curta `docs/en/phase-1.md` não possui arquivo traduzido separado; seu conteúdo operacional está coberto pelo relatório da Fase 1 e pelo contrato de comandos.
