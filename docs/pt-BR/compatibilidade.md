# Versionamento e migração

Estado: contrato de compatibilidade atual do beta privado Linux e da candidata 1.0. Nenhuma das branches oferece comando `upgrade` ou implementação de migração de conteúdo, pois não existe formato de conteúdo mais novo.

## Inventário atual de versões

| Domínio de versão | Valor atual | Armazenado em |
|---|---:|---|
| Produto | `0.2.0-beta.1` na `main`; `1.0.0` na candidata da Fase 6/auditoria final | Metadados do pacote Cargo |
| Formato da instância | `1` | `.engcrate/instance.json`, campo `format_version` |
| Schema dos documentos Markdown | `1` | Frontmatter YAML, campo `schema_version` |
| Schema do registro local | `1` | Registro na configuração do usuário, campo `registry_version` |
| Schema do índice de busca | `2` | SQLite `PRAGMA user_version` |

Esses domínios de versão são independentes. Valores numéricos iguais não significam compatibilidade compartilhada nem exigem aumento sincronizado. O índice SQLite é derivado do Markdown e pode ser reconstruído; ele não exige migração de conteúdo.

## Comportamento de compatibilidade

Formatos desconhecidos ou não suportados do marcador da instância falham na validação durante seu carregamento. Versões desconhecidas ou ausentes do schema de documentos Markdown falham na validação e bloqueiam escritas nativas de criação de conteúdo. Antes de esses comandos gravarem, o Engcrate inspeciona todos os documentos Markdown gerenciados; conteúdo ilegível, malformado ou impossível de percorrer também bloqueia essas escritas, pois não é possível estabelecer o inventário completo de formatos.

O `import --apply` é deliberadamente regido pelas próprias regras de segurança de destino e colisão do importador, e não por essa verificação global de formato. Ele pode prosseguir quando um documento gerenciado existente tem uma versão de schema desconhecida, mas não pode sobrescrever esse documento; cada destino de importação continua sujeito às verificações de caminho e colisão do planejador. O dry-run da importação continua sendo somente leitura. Validação e exportação somente leitura continuam disponíveis, e a exportação preserva os bytes de origem.

Atualmente não existe um formato mais novo de instância ou documento para migrar de ou para. Portanto, nenhuma migração é executada e não existe um comando `upgrade` fictício. Uma futura mudança no formato de conteúdo deverá definir uma transição real entre formato de origem e destino antes da implementação da ferramenta de migração.

## Requisitos para migrações futuras

Quando uma migração real for definida, ela deverá detectar as versões de origem, oferecer dry-run sem gravação, gerar relatório por arquivo e diff legível por humanos, criar backup recuperável, aplicar alterações atomicamente, verificar os resultados e oferecer rollback. Nunca deverá sobrescrever notas escritas pelo usuário. Versões de schema de documento desconhecidas ou não suportadas deverão bloquear a migração de conteúdo.

## Decisão de aceite da Fase 6

A implementação da ferramenta de migração está explicitamente **fora dos critérios de aceite da Fase 6 e da versão 1.0**. Os formatos de instância e dos documentos Markdown continuam na versão 1; não existe transição de conteúdo entre uma versão de origem e outra de destino, e o índice SQLite de busca é descartável e reconstruível. Portanto, o critério de migração não se aplica a esta versão: não é uma pendência que bloqueia o lançamento. A primeira mudança futura que exigir um formato incompatível de instância ou documento deverá definir e entregar o projeto de migração, dry-run, backup, aplicação atômica, verificação e rollback antes de lançar essa mudança de formato.
