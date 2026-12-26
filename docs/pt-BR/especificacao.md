# Especificação do Engcrate

Estado: baseline da Fase 0, sujeito à auditoria. A especificação normativa detalhada permanece em `docs/en/`; este documento resume o produto em português e registra integralmente as decisões de captura e configuração de instâncias. Não é tradução integral de todos os contratos.

## 1. Produto

Engcrate é um segundo cérebro local para engenharia de software e trabalho com projetos. Arquivos Markdown e Git são a fonte da verdade. A branch `main` integrada corresponde ao beta privado Linux `0.2.0-beta.1`. A candidata da Fase 6/auditoria final é a versão `1.0.0` e implementa importação Markdown/Obsidian e exportação independente em Markdown. Migração de formato de conteúdo não foi implementada intencionalmente porque não existe formato de conteúdo mais novo. Um servidor MCP local, somente leitura, entrega contexto selecionado a clientes de IA. Obsidian pode visualizar e editar Markdown, mas não é requisito nem define o formato.

### Objetivos
1. Capturar contexto útil em menos de um minuto, sem classificação prévia.
2. Manter todo o conteúdo legível sem Engcrate instalado.
3. Tratar estado de projeto, decisões, runbooks e postmortems como elementos de primeira classe.
4. Oferecer busca textual em português e inglês, ignorando diacríticos.
5. Expor contexto limitado e somente leitura via MCP.
6. Como objetivo de longo prazo, tornar futuras importações e migrações seguras, explicáveis e reversíveis.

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
O estágio atual é um beta privado somente para Linux. Linux é a única plataforma oferecida e validada nesta etapa; a documentação do produto não deve prometer suporte nem datas para Windows ou macOS. O escopo de longo prazo continua incluindo Linux, macOS e Windows como intenção interna do projeto, não compromisso público. O código deve permanecer portável desde o início: usar APIs de caminho da biblioteca padrão, não presumir separadores, permissões, comportamento de processos ou semântica de filesystem Unix, e testar entradas hostis de caminhos Windows mesmo no Linux. A prova multiplataforma e os binários dessas plataformas ficam adiados até o Marcelo aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. Qualquer execução de matriz exige autorização explícita. Canais de distribuição além do beta privado Linux não fazem parte desta etapa. Software sob MIT; o conteúdo pertence ao autor.

## 4. Estrutura e metadados da instância
A raiz escolhida pelo usuário é a raiz da instância. Estrutura de conteúdo:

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
.engcrate/instance.json
```

O marcador `.engcrate/instance.json` é obrigatório e sua localização identifica a raiz. Contém `format_version: 1`, UUID `instance_id`, data RFC3339 `created_at` e `preferred_language` opcional. Não contém caminho absoluto, para que a instância possa ser movida ou clonada sem perder identidade. O contrato é validado por `schemas/instance.schema.json`.

O registro de instâncias é separado dos dados e fica fora do repositório Git:
- Linux: `$XDG_CONFIG_HOME/engcrate/instances.json`; se `XDG_CONFIG_HOME` não existir, `~/.config/engcrate/instances.json`.
- macOS: `~/Library/Application Support/Engcrate/instances.json`.
- Windows: `%APPDATA%\\Engcrate\\instances.json`.

Esse registro local contém uma lista de instâncias com UUID, caminho absoluto atual e rótulo opcional, além de `active_instance_id` opcional para indicar a seleção padrão. O schema é `schemas/registry.schema.json`. Caminhos absolutos são dados locais da máquina e nunca são sincronizados com a instância. Ao mover uma instância, o caminho registrado deve ser atualizado ou ela deve ser registrada novamente, sempre conferindo o UUID do marcador.

### Descoberta e seleção da instância ativa
A resolução é determinística e usa a primeira fonte válida nesta ordem:
1. `--instance <caminho-ou-UUID>` informado no comando. UUID é resolvido pelo registro; caminho deve conter marcador válido.
2. Variável `ENGCRATE_INSTANCE`, interpretada como caminho ou UUID registrado.
3. Busca ascendente a partir do diretório de trabalho atual, usando o marcador mais próximo `.engcrate/instance.json`.
4. Instância padrão indicada por `active_instance_id` no registro, desde que caminho e UUID do marcador confiram.

Se a seleção explícita ou a variável de ambiente apontar para caminho inexistente, marcador inválido ou UUID divergente, o comando falha com erro acionável. Não cai silenciosamente para outra instância. Se nenhuma fonte resolver uma instância, falha e explica como registrar ou selecionar. Uma execução nunca combina nem pesquisa múltiplas raízes.

Comandos de gerenciamento:
- `instance register <caminho> [--label <rótulo>]`: verifica o marcador e registra uma instância existente.
- `instance list`: lista instâncias registradas e indica a seleção padrão.
- `instance use <UUID>`: escolhe a instância padrão.
- `instance current`: mostra a instância resolvida.
- `--instance` e `ENGCRATE_INSTANCE` são substituições por execução e não alteram a seleção padrão.

`init` cria o marcador e registra a nova instância, mas não substitui silenciosamente a seleção padrão existente. Escritas no registro são atômicas. `doctor` informa qual fonte selecionou a instância e diagnostica inconsistências.

Metadados e índice gerados ficam em `.engcrate/` e podem ser reconstruídos quando aplicável. `.obsidian/` é ignorado pelo Git por padrão e não é necessário.

## 5. Tipos e nomes
Tipos oficiais: `capture`, `project-state`, `decision`, `project-note`, `reference`, `map`, `runbook`, `postmortem`.

Nomes de arquivo estáveis em ASCII, minúsculos e kebab-case. O título interno usa o idioma do usuário. Links Markdown relativos são o padrão portátil; wikilinks não são. Quando a importação for implementada, wikilinks Obsidian deverão ser convertidos quando o destino for inequívoco. Links ambíguos ou sem destino deverão ser relatados, nunca adivinhados.

## 6. Contrato fechado de captura
Captura é o caminho de entrada sem classificação. A decisão é fechada: o usuário digita somente o texto da nota. Não escolhe tipo, projeto, coleção, tags, título nem datas. A CLI gera automaticamente todo o frontmatter YAML e o destino do arquivo.

Para cada captura nova, a CLI:
- define `schema_version: 1` e `type: capture`;
- gera um UUID para `id`;
- gera `created_at` e `updated_at` em UTC, no formato RFC3339;
- deriva `title` da primeira linha não vazia do texto, removendo espaços no início e no fim;
- preserva o corpo digitado;
- gera nome de arquivo estável em kebab-case e grava em `inbox/`.

Nenhuma pergunta de classificação ou metadados pode ser acrescentada a esse fluxo. Da execução do comando até salvar a nota, a captura deve levar menos de um minuto para alguém que acabou de instalar o programa. Isso é requisito normativo, não sugestão de UX.

## 7. Projetos e organização
Projetos são contêineres de conhecimento, não quadros de tarefas. `projects/<slug>/state.md` é o estado atual autoritativo e contém o próximo passo. Decisões são registros imutáveis em `decisions/`; uma decisão substituída gera novo registro ligado ao anterior. Notas de projeto guardam contexto complementar. Runbooks e postmortems podem pertencer a um projeto ou ficar como referências. Não existe gerenciador de tarefas.

## 8. Contrato da CLI 1.0
Comandos previstos:

| Comando | Finalidade |
|---|---|
| `init` | Criar instância, marcador e registro |
| `capture` | Capturar somente o texto; gerar frontmatter e nome automaticamente |
| `today` | Mostrar capturas recentes e contexto útil |
| `instance register` | Registrar instância existente |
| `instance recover` | Recuperar registro local corrompido usando uma instância válida |
| `instance list` | Listar instâncias registradas |
| `instance use` | Selecionar instância padrão |
| `instance current` | Mostrar instância resolvida |
| `project new` / `project status` | Criar projeto / ler estado |
| `decision new` | Criar registro de decisão |
| `note new` | Criar nota de projeto |
| `search` | Pesquisar texto indexado |
| `validate` | Validar metadados, links, nomes e estrutura |
| `index rebuild` | Reconstruir índice derivado |
| `doctor` | Diagnosticar instância e ambiente |
| `mcp` | Executar MCP local somente leitura via stdio |
| `version` | Exibir versões do produto e formatos |

A `main` integrada oferece os comandos do beta 0.2. A candidata da Fase 6/auditoria final também implementa `import`, `import recover` e `export`. `upgrade` permanece intencionalmente indisponível porque não existe formato de conteúdo mais novo.

Qualquer comando aceita `--instance <caminho-ou-UUID>`. A variável `ENGCRATE_INSTANCE` também pode selecionar por caminho ou UUID. Precedência completa: argumento explícito, variável de ambiente, marcador ancestral mais próximo, instância padrão do registro. Seleção explícita inválida falha sem fallback. Comandos de leitura/validação oferecem saída humana e `--json` estável. Erros informam arquivo, linha quando aplicável, causa e correção.

## 9. Busca e índice
Busca textual em português/inglês, sem diferenciar acentos, baseada em SQLite FTS5. Pesquisa títulos, corpos, tags e metadados de projeto. O schema de documentos v1 não possui campo de coleção, e a busca por coleções não está implementada. Sem embeddings ou banco vetorial. O índice é derivado e pode ser reconstruído a partir do Markdown. Corpus de avaliação versionado, meta de recall@10 >= 0,90 e latência documentada para 10 mil notas. A implementação de busca do produto está fora da Fase 0.

## 10. Anexos
Anexos podem ser armazenados em `attachments/` e referenciados por links Markdown relativos. A candidata 1.0 valida nomes ASCII minúsculos em kebab-case, contenção de symlinks, a allowlist de conteúdo da ADR 0010 (JPEG, PNG, GIF, WebP, PDF e texto puro UTF-8), limite de 10 MiB por arquivo e aviso agregado acima de 100 MiB. SVG e formatos executáveis são rejeitados. Somente arquivos `.gitkeep` vazios são aceitos como placeholders de diretório. A importação aplica a mesma allowlist e o mesmo limite por arquivo. A exportação publica uma árvore independente de Markdown e anexos, preserva bytes de arquivos regulares armazenados e recusa destinos não vazios. O beta 0.2 integrado à `main` é anterior à implementação da Fase 6; a candidata permanece separada e ainda não foi integrada. O Engcrate nunca executa nem abre anexos automaticamente em prévia.

## 11. Importação e exportação
A candidata da Fase 6/auditoria final implementa `engcrate import <ORIGEM>` para diretórios Markdown genéricos e vaults Obsidian, com dry-run como padrão e `--apply` explícito, além de exportação independente em Markdown e anexos. O [desenho bilíngue da importação](importacao.md) define o layout fechado de destinos, inspeção de anexos pelo conteúdo, preservação de frontmatter desconhecido, conversão de links, recusa de colisões e rollback com journal. A candidata não está integrada à `main`; a validação local final após as correções desta auditoria ainda precisa ser executada pelo responsável.

## 12. Git e sincronização
Git é o único mecanismo de sincronização. Não há commit, push ou sincronização automática por agente.

## 13. Compatibilidade e migração
Versão SemVer do produto, versão do formato de conteúdo e versão interna do schema do índice são independentes. Mudança no índice não exige migração de notas; o índice pode ser apagado e reconstruído.

Quando a ferramenta de migração de conteúdo for implementada, deverá detectar a versão de origem, oferecer dry-run sem gravação, gerar relatório por arquivo e diff legível, criar backup recuperável, aplicar alterações atomicamente, verificar o resultado e permitir rollback. Nunca deverá sobrescrever nota criada pelo usuário e deverá falhar de forma segura diante de formato futuro desconhecido. O beta atual não possui comando `upgrade` nem implementação de migração de conteúdo.

## 14. Validação e erros
Validação cobre frontmatter, campos obrigatórios, tipo conhecido, nomes estáveis, links relativos, política de anexos e caminhos reservados. Modo estrito é opcional e adequado para CI. Alertas de segredo não podem imprimir o conteúdo encontrado: apenas caminho, linha e categoria.

## 15. Limites do MCP
MCP local via stdio, somente leitura na 1.0. Ferramentas: pesquisar notas, ler nota, listar projetos, ler estado, listar/ler decisões, validar instância e listar capturas recentes.

O servidor confina caminhos à raiz da instância ativa, resolve symlinks antes de verificar contenção, bloqueia traversal e symlinks que escapem da raiz e limita bytes lidos e quantidade de resultados. Conteúdo retornado é explicitamente não confiável. Não existem ferramentas de escrita, exclusão, shell, rede ou leitura arbitrária de arquivos. Não há listener HTTP público.

## 16. Qualidade e release
Testes unitários, golden, fixtures, integração, E2E, protocolo MCP e entradas hostis. A CI permanece pausada por decisão explícita do Marcelo. O beta privado é validado localmente somente no Linux. A matriz completa Linux/macOS/Windows e os binários multiplataforma ficam adiados até depois do uso real aprovado no Linux e da futura decisão de abertura pública do repositório, sempre com autorização explícita. Os arquivos CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, SUPPORT, templates de issues/PR e changelog são preparados durante o beta privado, mas não publicados enquanto o repositório continuar privado. Meta de recall@10 >= 0,90; latência em 10 mil notas documentada.

## 17. Política de dependências
Preferir biblioteca padrão. Toda dependência nova exige justificativa escrita, licença compatível com MIT, manutenção ativa e testes. Dependência não entra apenas por conveniência.

## 18. Limites das fases
Fase 0 entrega especificações, schemas, exemplos fictícios válidos, ADRs, modelo de ameaças e spike descartável de FTS5. Nenhuma implementação do produto. Fases posteriores: template/núcleo, CLI, busca, MCP, beta e 1.0. Cada fase exige aprovação explícita do responsável.

## 19. Estado da documentação em português

A documentação normativa listada na Fase 0 foi traduzida para pt-BR durante a Fase 5. Os equivalentes atuais são:

- [Formato de conteúdo](formato.md), equivalente a docs/en/format.md.
- [Contrato dos comandos](comandos.md), equivalente a docs/en/commands.md.
- [Contrato MCP](contrato-mcp.md), equivalente a docs/en/mcp-contract.md.
- [Compatibilidade e migração](compatibilidade.md), equivalente a docs/en/compatibility.md.
- [Modelo de ameaças](modelo-de-ameacas.md), equivalente a docs/en/threat-model.md.
- ADRs 0001 a 0011 em adr/.
- [Relatório da Fase 0](fase-0.md), equivalente a docs/en/phase-0-report.md.

Os documentos novos da Fase 5 também possuem versões nos dois idiomas: instalação Linux, primeiro uso, changelog e políticas de comunidade. A equivalência técnica passou por revisão cruzada EN/PT-BR concluída na Fase 5; a existência de uma tradução, por si só, não substitui essa revisão.
