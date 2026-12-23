# Especificação do Engcrate (equivalente em português)

Estado: baseline da Fase 0, sujeito à auditoria. A especificação normativa em inglês permanece em `docs/en/`; este documento é seu equivalente em português.

## 1. Produto

Engcrate é um segundo cérebro local para engenharia de software e trabalho com projetos. Arquivos Markdown e Git são a fonte da verdade. Uma CLI em Rust captura, organiza, pesquisa, importa, exporta e valida a base. Um servidor MCP local, somente leitura, entrega contexto selecionado a clientes de IA. Obsidian pode visualizar e editar Markdown, mas não é requisito nem define o formato.

### Objetivos
1. Capturar contexto útil em menos de um minuto, sem classificação prévia.
2. Manter todo o conteúdo legível sem Engcrate instalado.
3. Tratar estado de projeto, decisões, runbooks e postmortems como elementos de primeira classe.
4. Oferecer busca textual em português e inglês, ignorando diacríticos.
5. Expor contexto limitado e somente leitura via MCP.
6. Tornar importações e migrações seguras, explicáveis e reversíveis.

### Fora do escopo da versão 1.0
Gerenciador de tarefas, colaboração multiusuário, sincronização remota, serviço hospedado, MCP HTTP público, embeddings, busca vetorial, IA embutida, chaves de API, telemetria, criptografia/bloqueio, classificação automática e escrita por agentes.

## 2. Princípios e fonte da verdade
- Markdown é canônico. Git é o único mecanismo de sincronização.
- SQLite FTS5 é índice derivado, descartável e reconstruível.
- Obsidian é visualizador/editor opcional.
- Operações locais não dependem de rede.
- Commit e push são sempre ações humanas; Engcrate e agentes nunca fazem isso automaticamente.
- Podem existir várias instâncias, mas cada execução resolve exatamente uma e nunca consulta várias juntas.
- Conteúdo de notas, importações, anexos e resultados MCP é dado não confiável, nunca instrução executável.

## 3. Plataformas e distribuição
Linux, macOS e Windows são alvos desde o beta. Entrega em binário Rust único, sem runtime separado. Distribuição principal por GitHub Releases com checksums SHA-256 e `cargo install`; Homebrew e winget ficam para depois do beta. Software sob MIT; o conteúdo pertence ao autor.

## 4. Estrutura da instância
A instância é um repositório Git com esta estrutura inicial:

```text
inbox/
projects/<slug>/state.md
projects/<slug>/decisions/
projects/<slug>/notes/
reference/maps/
archive/
attachments/
templates/
AGENTS.md
README.md
```

Metadados e índice gerados ficam em diretório interno reservado `.engcrate/`, seguro para apagar e reconstruir. `.obsidian/` é ignorado pelo Git por padrão e não é necessário para usar a base.

## 5. Tipos e nomes
Tipos oficiais: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`.

Nomes de arquivo estáveis em ASCII, minúsculos e kebab-case. O título interno usa o idioma do usuário. Links Markdown relativos são o padrão portátil; wikilinks não são. Na importação, wikilinks Obsidian são convertidos quando o destino é inequívoco. Links ambíguos ou sem destino são relatados, nunca adivinhados.

## 6. Captura e organização
Captura não exige escolher tipo, projeto ou coleção. O registro vai para `inbox/` e pode ser organizado depois. O fluxo deve levar menos de um minuto para alguém que acabou de instalar.

Projetos são contêineres de conhecimento, não quadros de tarefas. `projects/<slug>/state.md` é o estado atual autoritativo e contém o próximo passo. Decisões são registros imutáveis em `decisions/`; notas de projeto guardam contexto complementar. Runbooks e postmortems podem pertencer a um projeto ou ficar como referências. Não existe gerenciador de tarefas.

## 7. Contrato da CLI 1.0
Comandos previstos:

| Comando | Finalidade |
|---|---|
| `init` | Criar instância e estrutura inicial |
| `capture` | Capturar conteúdo sem classificação |
| `today` | Mostrar capturas recentes e contexto útil |
| `project new` | Criar projeto e estado inicial |
| `project status` | Ler estado do projeto |
| `decision new` | Criar registro de decisão |
| `note new` | Criar nota de projeto |
| `search` | Pesquisar texto indexado |
| `validate` | Validar metadados, links, nomes e estrutura |
| `index rebuild` | Reconstruir índice derivado |
| `doctor` | Diagnosticar instância e ambiente |
| `export` | Exportar Markdown legível e anexos |
| `import` | Importar Markdown genérico ou vault Obsidian |
| `upgrade` | Migrar versões de formato com segurança |
| `mcp` | Executar MCP local somente leitura via stdio |
| `version` | Exibir versões do produto e formatos |

Comandos de leitura/validação oferecem saída humana e `--json` estável. Erros informam arquivo, linha quando aplicável, causa e correção. Mudança de semântica exige ADR e atualização da especificação.

## 8. Busca e índice
Busca textual em português/inglês, sem diferenciar acentos, baseada em SQLite FTS5. Pesquisa corpo das notas e tags/coleções. Sem embeddings ou banco vetorial. O índice é derivado e pode ser reconstruído a partir do Markdown. Corpus de avaliação versionado, meta de recall@10 >= 0,90 e latência documentada para 10 mil notas. A implementação de busca do produto está fora da Fase 0.

## 9. Anexos
Anexos ficam em `attachments/`, ligados por caminhos Markdown relativos e nunca embutidos no corpo da nota. A implementação deve impor allowlist de tipos, tamanho máximo configurável e aviso quando o repositório crescer além de um limite documentado. Valores padrão exigem ADR antes do código de produto.

## 10. Importação e exportação
Importação aceita diretórios Markdown genéricos e vaults Obsidian. Por padrão, produz relatório dry-run antes de gravar. Converte wikilinks resolvíveis, preserva texto sempre que possível e relata colisões, construções não suportadas e links sem resolução. `.obsidian/` não é dado canônico e fica ignorado pelo Git. Exportação gera árvore completa de Markdown legível e anexos, sem exigir Engcrate para leitura.

## 11. Git e instâncias
Git é o único mecanismo de sincronização. Não há commit, push ou sincronização automática por agente. Usuário pode manter instâncias distintas, mas cada execução escolhe exatamente uma. A resolução da instância ativa deve ser explícita, documentada e verificada por `doctor`.

## 12. Compatibilidade e migração
Versão SemVer do produto, versão do formato de conteúdo e versão interna do schema do índice são independentes. Mudança no índice não exige migração de notas; o índice pode ser apagado e reconstruído.

Toda migração de conteúdo deve detectar a versão de origem, oferecer dry-run sem gravação, gerar relatório por arquivo e diff legível, criar backup recuperável, aplicar alterações atomicamente, verificar o resultado e permitir rollback. Nunca sobrescrever nota criada pelo usuário. Formato futuro desconhecido bloqueia escrita e migração.

## 13. Validação e erros
Validação cobre frontmatter, campos obrigatórios, tipo conhecido, nomes estáveis, links relativos, política de anexos e caminhos reservados. Modo estrito é opcional e adequado para CI. Alertas de segredo não podem imprimir o conteúdo encontrado: apenas caminho, linha e categoria.

## 14. Limites do MCP
MCP local via stdio, somente leitura na 1.0. Ferramentas: pesquisar notas, ler nota, listar projetos, ler estado, listar/ler decisões, validar instância e listar capturas recentes.

O servidor confina caminhos à raiz da instância ativa, resolve symlinks antes de verificar contenção, bloqueia traversal e symlinks que escapem da raiz e limita bytes lidos e quantidade de resultados. Conteúdo retornado é explicitamente não confiável. Não existem ferramentas de escrita, exclusão, shell, rede ou leitura arbitrária de arquivos. Não há listener HTTP público.

## 15. Qualidade e release
Testes unitários, golden, fixtures, integração, E2E, protocolo MCP e entradas hostis. CI executa lint, testes, validação de schemas/exemplos e smoke do binário em Linux/macOS/Windows. Meta de recall@10 >= 0,90; latência em 10 mil notas documentada. Antes do lançamento público: CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, SUPPORT, templates de issues/PR e changelog curado.

## 16. Política de dependências
Preferir biblioteca padrão. Toda dependência nova exige justificativa escrita, licença compatível com MIT, manutenção ativa e testes. Dependência não entra apenas por conveniência.

## 17. Limites das fases
Fase 0 entrega especificações, schemas, exemplos fictícios válidos, ADRs, modelo de ameaças e spike descartável de FTS5. Nenhuma implementação do produto. Fases posteriores: template/núcleo, CLI, busca, MCP, beta e 1.0. Cada fase exige aprovação explícita do responsável.
