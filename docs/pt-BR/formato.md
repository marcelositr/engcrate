# Contrato do formato de conteúdo

Cada documento Markdown gerenciado começa com frontmatter YAML delimitado por três hífens, uma linha em branco e depois Markdown comum. UTF-8 é obrigatório; LF é canônico e CRLF é tolerado. Campos comuns obrigatórios: schema_version igual a 1, type, title não vazio, created_at e updated_at em RFC3339. Opcionais: UUID em `id`, slug de projeto em `project`, tags em kebab-case, status definido pelo tipo e proveniência em `source`. O schema valida o formato UUID, mas não garante unicidade entre documentos da mesma instância. A validação estrita rejeita chaves desconhecidas em documentos nativos gerenciados. O importador preserva chaves desconhecidas do frontmatter e as relata; nunca as descarta silenciosamente.

## Documento de captura automática

O fluxo de captura sem classificação gera todos os metadados. O usuário fornece somente o corpo Markdown. A CLI define schema_version 1, type capture, UUID gerado em id, created_at e updated_at em RFC3339 UTC e title derivado da primeira linha não vazia do corpo, após remover espaços ao redor. O corpo é preservado sem alteração. Nenhum projeto, coleção, tag, tipo ou data é solicitado. A CLI gera um nome de arquivo estável em kebab-case e grava em inbox/. Esse comportamento é normativo, não uma conveniência opcional.

Tipos: capture (inbox, pode não ter classificação); project-state (um state.md por projeto, corpo contém situação atual e próximo passo); decision (imutável, status proposed/accepted/superseded/rejected; substituição cria novo registro vinculado); project-note; reference; map; runbook (pré-requisitos e recuperação/rollback no corpo); postmortem (impacto, linha do tempo, causas, ações e acompanhamento).

## Metadados da instância e registro

Toda raiz de instância contém .engcrate/instance.json. A localização do marcador define a raiz e contém format_version 1, UUID instance_id, created_at e preferred_language opcional; deliberadamente não contém caminho absoluto. Consulte schemas/instance.schema.json.

Um registro local da máquina, fora do vault, guarda UUID, caminho absoluto e rótulo opcional de cada instância registrada, além de active_instance_id opcional. O registro não faz parte do Git e é definido por schemas/registry.schema.json. Seus caminhos por plataforma e a precedência de seleção da instância ativa são normativos em docs/en/specification.md.

Caminhos são ASCII minúsculo em kebab-case, relativos à raiz da instância. Links Markdown relativos são canônicos. Caminhos locais absolutos, URIs file específicas da máquina e wikilinks falham na validação estrita. A resolução de links deve permanecer dentro da instância. Destinos de anexos que não sejam Markdown devem ficar em `attachments/`. O validador da candidata 1.0 aplica nomes portáveis em ASCII minúsculo no padrão kebab-case, contenção de symlinks, allowlist de conteúdo JPEG/PNG/GIF/WebP/PDF/texto UTF-8 e limite de 10 MiB por arquivo; emite aviso quando o total agregado armazenado ultrapassa 100 MiB. O importador aplica a mesma allowlist e o mesmo limite por arquivo. A exportação preserva deliberadamente todos os arquivos regulares já armazenados em `attachments/`, inclusive payloads legados ou não permitidos. Somente arquivos `.gitkeep` vazios são aceitos como placeholders de diretório. Caminhos são identificadores legíveis; UUID opcional mantém identidade em renomeações/importações. Versões do produto, formato e índice são independentes; o formato v1 não exige índice.

Consulte schemas/ e examples/valid/ para fixtures normativas; todas as entidades dos exemplos são fictícias.
