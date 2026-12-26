# Relatório da Fase 6: importação Markdown e exportação independente

Data: 2026-12-26  
Branch: `fix/import-recovery-roll-forward` (baseada na candidata revisada `audit/final-code-docs`)  
Versão do produto: candidata `1.0.0`; a `main` integrada continua em `0.2.0-beta.1`  
Estado: **AUDITORIA FINAL DE CÓDIGO EM ANDAMENTO; TESTES DIRECIONADOS DA RECUPERAÇÃO APROVADOS; ACEITE DO RELEASE PENDENTE**

## Escopo e decisões

A Fase 6 adiciona importação genérica de Markdown e vaults Obsidian, exportação independente de Markdown e anexos, salvaguardas de compatibilidade, testes hostis e documentação bilíngue para o release.

O critério de migração foi explicitamente retirado do aceite da Fase 6 e da versão 1.0 com aprovação do dono. Os formatos de instância e documento continuam na versão 1; não existe transição de conteúdo entre uma versão de origem e outra de destino. O índice de busca SQLite é derivado e reconstruível. Uma futura mudança incompatível de formato deverá entregar um projeto real de migração, dry-run, relatório e diff por arquivo, backup recuperável, aplicação atômica, verificação e rollback antes de lançar esse formato. Não existe comando `upgrade` fictício.

As alterações candidatas permanecem isoladas na branch privada `fix/import-recovery-roll-forward`, baseada na candidata revisada `audit/final-code-docs`. Ainda não foram integradas à `main`. O repositório continua privado e a CI do GitHub Actions permanece pausada por decisão explícita do dono.

## Comportamentos entregues

### Importação

- Aceita um diretório Markdown genérico ou vault Obsidian; ignora `.obsidian/` e `.git/`.
- Dry-run é o padrão. A aplicação exige `--apply` explícito.
- Inventaria entradas da origem sem seguir links simbólicos e identifica anexos pelos bytes, sem confiar em extensões ou metadados MIME.
- Preserva o frontmatter desconhecido da origem no corpo do documento importado e relata suas chaves.
- Classifica capturas, estados de projeto e decisões somente quando há evidência explícita; notas genéricas sem projeto tornam-se referências.
- Resolve wikilinks somente quando não há ambiguidade. Links quebrados ou ambíguos são preservados e relatados, nunca adivinhados.
- Relata entradas importadas, convertidas, excluídas, conflitantes, não resolvidas e com metadados desconhecidos, além de avisos sobre anexos.
- Recusa destinos existentes e colisões. Nunca sobrescreve conteúdo do usuário.
- Usa staging e journal de recuperação para rollback em falhas normais de aplicação e roll-forward idempotente após publicação interrompida. A árvore de origem permanece somente leitura.

### Exportação

- Produz uma árvore independente de Markdown e anexos, legível sem o Engcrate.
- Dry-run é o padrão e não cria o destino.
- O diretório-pai do destino precisa existir. O próprio destino deve estar ausente ou ser um diretório vazio existente; destinos não vazios são recusados.
- Preserva bytes de Markdown e anexos e links relativos portáveis; a instância de origem não é modificada.
- Não sobrescreve uma exportação anterior.

### Compatibilidade e anexos

- Formatos desconhecidos ou não suportados do marcador da instância falham na validação. Versões de schema de documento desconhecidas ou ausentes falham na validação e bloqueiam escritas nativas de criação de conteúdo.
- As versões do produto, instância, documento, registro e índice de busca são independentes.
- Importação e validação aplicam a política aprovada de identificação de anexos: JPEG, PNG, GIF, WebP, PDF e texto puro UTF-8; 10 MiB por arquivo; aviso agregado acima de 100 MiB. A identificação é baseada em assinaturas e heurísticas, não em validação estrutural completa.
- A exportação preserva deliberadamente, byte a byte, todos os anexos regulares já armazenados, inclusive arquivos legados ou não permitidos que o validador possa sinalizar. O limite agregado continua sendo apenas um aviso, não um bloqueio.
- Migração não se aplica a esta versão porque não existe transição incompatível de formato de conteúdo.

## Evidências de verificação Linux

O dono executou a suíte local completa de validação no Linux na linha de base do commit `4ceb290`, após a correção de `.gitkeep` na importação/exportação. Esta é uma evidência histórica de linha de base, não o resultado do patch mais recente de recuperação:

| Verificação | Resultado |
|---|---:|
| Testes unitários | 97 aprovados |
| CLI E2E | 33 aprovados |
| Testes golden | 4 aprovados |
| Import E2E | 23 aprovados |
| MCP E2E | 21 aprovados |
| Search E2E | 2 aprovados, 1 ignorado (benchmark manual de 10 mil notas) |
| Write-confinement E2E | 1 aprovado |
| **Total** | **181 aprovados, 0 falhas, 1 ignorado** |
| `cargo fmt --all -- --check` | Aprovado |
| `git diff --check` | Aprovado |

Esse resultado de 181 testes é evidência da linha de base no commit `4ceb290`. Na candidata da auditoria final, `cargo test --all-targets` passou posteriormente com 189 aprovados, 0 falhas e 1 ignorado, antes do patch final de recuperação roll-forward. Depois desse patch, o dono executou `cargo test --lib import::tests`: 32 aprovados, 0 falhas. A suíte completa de todos os alvos não foi repetida após essa alteração pontual de recuperação. Nenhum resultado de CI é alegado.

## Linha de base do MCP Inspector externo

Na linha de base candidata 1.0, antes da branch de auditoria final, o responsável concluiu o handshake do MCP Inspector e exercitou as oito ferramentas anunciadas. Todas as chamadas retornaram `isError: false`; todas as ferramentas foram anotadas como somente leitura, e as respostas carregaram o marcador de fronteira de dados não confiáveis da instância. O modo estrito do Inspector reportou zero erros e dois avisos de portabilidade: as propriedades opcionais `project` e `types` usam tipos union válidos do JSON Schema (`["string","null"]` e `["array","null"]`). Alguns clientes que implementam somente um subconjunto restrito de schemas com tipo único podem rejeitar ou ignorar essas constraints. É um aviso de compatibilidade de clientes, não um resultado de JSON Schema inválido. O Inspector foi executado novamente após as alterações da auditoria final e antes do patch posterior, restrito à recuperação de importação; esse patch não alterou o código MCP. O modo estrito reportou 0 erros e os mesmos 2 avisos de portabilidade em schemas válidos. As oito chamadas de ferramentas passaram; verificações negativas de traversal, diretórios reservados, arquivos com segredos e symlinks para fora da instância foram bloqueadas sem expor conteúdo secreto.

## Correções da auditoria final (2026-12-26)

A candidata isolada atual acrescenta nove testes de regressão, incluindo o teste de recuperação de importação, e as seguintes correções à linha de base anteriormente validada. A suíte completa e os resultados direcionados posteriores à correção estão registrados acima; a CI não foi executada por decisão explícita:

- A validação ignora `.gitkeep` somente quando é um placeholder vazio. Placeholders não vazios são rejeitados em conteúdo gerenciado e anexos.
- A detecção de SVG também rejeita elementos raiz XML que usam prefixo de namespace.
- O inventário da origem da exportação é iterativo e limitado a 4.096 entradas de filesystem e 32 níveis de diretório, evitando recursão e crescimento de inventário sem limite.
- A validação de Markdown gerenciado agora percorre diretórios iterativamente, sem recursão; um teste de regressão cobre 80 diretórios aninhados sem impor um novo limite de profundidade aos vaults nativos.
- A inspeção dos anexos preexistentes no destino da importação é limitada a 4.096 entradas e 32 níveis de diretório. A varredura da origem mantém seus limites independentes de 4.096 entradas, 32 níveis, 500 arquivos Markdown, 1 MiB por arquivo Markdown e 256 MiB de leitura total.
- Em Unix, a importação abre o componente final do arquivo de origem com `O_NOFOLLOW`, compara a identidade do arquivo aberto com a inspeção anterior e verifica metadados antes/depois da leitura. Corridas por substituição de diretórios-pai e modificações in-place que escapem das verificações de metadados continuam sendo riscos residuais de processo local; a importação não é snapshot do filesystem.
- Atualizações do registro usam `File::lock` da biblioteca padrão Rust 1.89, substituindo a implementação anterior exclusiva de Unix. Isso utiliza os backends Unix e Windows da biblioteca padrão. O teste E2E de registros concorrentes deixou de ser restrito a Unix e pode executar em todas as plataformas; a validação de runtime em Windows/macOS ainda não foi realizada.
- A exportação sincroniza o conteúdo dos arquivos copiados e a árvore de diretórios preparada antes da publicação; depois sincroniza o diretório-pai no Unix. A criação de instâncias e projetos sincroniza seus diretórios preparados e o pai no Unix. A sincronização de diretórios é explicitamente no-op em plataformas não Unix; portanto, não se promete durabilidade contra queda de energia nesses alvos.

Os testes locais também confirmaram: `cargo fmt --all` e a suíte direcionada de importação passaram após o patch de recuperação; a execução completa anterior da candidata teve 189 aprovados, 0 falhas e 1 ignorado. O build Release, `cargo audit` (123 dependências, sem achados), `cargo deny check` (as quatro verificações passaram, com cinco avisos visíveis de duplicidades transitivas), instalação isolada 1.0.0, varredura de links Markdown (100 arquivos/134 links/0 problemas) e verificações MCP Inspector foram concluídos antes do patch restrito à recuperação. Nenhum resultado de CI é alegado.

## Propriedades de segurança e limitações residuais

- A instalação da importação ocorre arquivo por arquivo, sem sobrescrita, e não é globalmente atômica para uma árvore com vários arquivos. Se o processo parar depois de publicar um destino, mas antes de registrá-lo no journal, a recuperação usa o plano completo do journal para avançar de forma idempotente: destinos com conteúdo correspondente são preservados, destinos ausentes são instalados após uma pré-verificação completa, e destinos conflitantes, simbólicos ou inseguros bloqueiam a recuperação sem serem sobrescritos. Todos os payloads preparados precisam existir: o journal só é gravado depois que todos os arquivos de payload e o diretório de staging foram sincronizados. A ausência de qualquer payload bloqueia a recuperação e preserva a área de staging e todos os destinos. A área de staging só é removida após a verificação dos destinos.
- As verificações de caminho da importação e do MCP rejeitam traversal estático e escapes por symlink. Verificações portáveis baseadas em caminhos não eliminam todas as corridas TOCTOU contra um processo local malicioso concorrente executado pelo mesmo usuário.
- A exportação verifica metadados da origem antes e depois de cada cópia, mas isso é detecção de mudanças, não snapshot do sistema de arquivos nem bloqueio. Um escritor concorrente pode produzir uma árvore de origem que não represente um único instante consistente, inclusive por mudanças que as verificações de metadados não detectem.
- Em Unix, a exportação percorre diretórios de origem relativamente a descritores retidos. O fallback não-Unix usa abertura baseada em caminhos e tem proteção mais fraca contra corridas de diretório/symlink. No Linux, a publicação fixa o diretório-pai do destino por descritor; fora do Linux, permanece uma limitação de corrida baseada em caminhos.
- A exportação exige que o diretório-pai do destino já exista e recusa destinos não vazios.
- A identificação de anexos é baseada em assinaturas e heurísticas, não em validação estrutural completa de imagens/PDF. A exportação preserva anexos regulares armazenados independentemente da allowlist de importação.
- A detecção de segredos é heurística. Um cliente MCP autorizado pode ler e exfiltrar conteúdo ao qual tenha permissão. O MCP é somente leitura, local via stdio e expõe exatamente oito ferramentas de leitura; não é sandbox contra acesso ao shell ou outro processo executado pelo mesmo usuário.
- Linux é a única plataforma validada para esta candidata. A prova de runtime em Windows/macOS e a CI multiplataforma estão adiadas. A CI permanece pausada.

## Exclusões deliberadas

A Fase 6 não entrega repositório público, publicação no crates.io, ação sobre domínio, binários multiplataforma, promessa de suporte a Windows/macOS, commits ou pushes Git automáticos, sincronização hospedada, telemetria, IA embutida, embeddings, gerenciador de tarefas, ferramentas MCP de escrita ou serviço hospedado pelo Engcrate.

## Critérios restantes para o release

Este relatório registra a candidata da Fase 6/1.0; não declara o lançamento 1.0 nem encerra a fase. A documentação bilíngue foi revisada em cruzamento e corrigida nesta branch. Restam os seguintes critérios:

1. A alteração mais recente da recuperação de importação passou na suíte direcionada (32/32 testes de importação); a suíte completa da candidata passou antes dessa alteração pontual (189 aprovados, 0 falhas e 1 ignorado). O build Release e as verificações de dependências também foram concluídos antes do patch restrito à recuperação.
2. Obter o aceite explícito do dono antes de integrar a candidata à `main` ou executar qualquer ação de release/publicação. Este relatório não implica merge, release ou publicação.

A implementação de migração não é critério de lançamento.