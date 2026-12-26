# Relatório da Fase 6: importação Markdown e exportação independente

Data: 2026-12-26  
Branch: `fix/import-recovery-roll-forward` (baseada na candidata revisada `audit/final-code-docs`)  
Versão do produto: candidata `1.0.0`; a `main` integrada continua em `0.2.0-beta.1`  
Estado: **APROVADA PARA MERGE; AINDA NÃO INTEGRADA; CI, TAG E RELEASE NÃO AUTORIZADOS**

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
- Usa staging e journal de recuperação versão 2 para roll-forward idempotente após publicação interrompida. Os registros de payload no journal incluem tamanho em bytes e SHA-256; a recuperação verifica os payloads preparados ou aceita um payload preparado ausente somente quando o destino já corresponde aos dois valores registrados. Uma recuperação interrompida preserva o journal e a área de staging para nova tentativa. A árvore de origem permanece somente leitura.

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

Esse resultado de 181 testes é evidência histórica da linha de base no commit `4ceb290`. Depois da aplicação das proteções de journal pendente na recuperação e no MCP, o dono executou `cargo test --all-targets` no HEAD final candidato `035ec84aa56201b6695e00c0395e6ab8c3e89363`: 194 aprovados, 0 falhas e 1 ignorado. A composição foi: 108 testes unitários, 33 CLI E2E, 4 golden, 25 import E2E, 22 MCP E2E, 2 search E2E e 1 write-confinement E2E. Os testes direcionados de regressão da recuperação/MCP também passaram. `cargo fmt --all -- --check` e `git diff --check` passaram. Nenhum resultado de CI é alegado.

## Linha de base do MCP Inspector externo

Na linha de base candidata 1.0, antes da branch de auditoria final, o responsável concluiu o handshake do MCP Inspector e exercitou as oito ferramentas anunciadas. Todas as chamadas retornaram `isError: false`; todas as ferramentas foram anotadas como somente leitura, e as respostas carregaram o marcador de fronteira de dados não confiáveis da instância. O modo estrito do Inspector reportou zero erros e dois avisos de portabilidade: as propriedades opcionais `project` e `types` usam tipos union válidos do JSON Schema (`["string","null"]` e `["array","null"]`). Alguns clientes que implementam somente um subconjunto restrito de schemas com tipo único podem rejeitar ou ignorar essas constraints. É um aviso de compatibilidade de clientes, não um resultado de JSON Schema inválido. O Inspector foi executado novamente após as alterações da auditoria final e antes do patch posterior, restrito à recuperação de importação; esse patch não alterou o código MCP. O modo estrito reportou 0 erros e os mesmos 2 avisos de portabilidade em schemas válidos. As oito chamadas de ferramentas passaram; verificações negativas de traversal, diretórios reservados, arquivos com segredos e symlinks para fora da instância foram bloqueadas sem expor conteúdo secreto.

## Correções da auditoria final (2026-12-26)

A candidata isolada atual inclui as seguintes correções à linha de base anteriormente validada. A suíte completa de 195 testes passou após as alterações de recuperação e MCP; a CI não foi executada por decisão explícita:

- A validação ignora `.gitkeep` somente quando é um placeholder vazio. Placeholders não vazios são rejeitados em conteúdo gerenciado e anexos.
- A detecção de SVG também rejeita elementos raiz XML que usam prefixo de namespace.
- O inventário da origem da exportação é iterativo e limitado a 4.096 entradas de filesystem e 32 níveis de diretório, evitando recursão e crescimento de inventário sem limite.
- A validação de Markdown gerenciado agora percorre diretórios iterativamente, sem recursão; um teste de regressão cobre 80 diretórios aninhados sem impor um novo limite de profundidade aos vaults nativos.
- A inspeção dos anexos preexistentes no destino da importação é limitada a 4.096 entradas e 32 níveis de diretório. A varredura da origem mantém seus limites independentes de 4.096 entradas, 32 níveis, 500 arquivos Markdown, 1 MiB por arquivo Markdown e 256 MiB de leitura total.
- Em Unix, a importação abre o componente final do arquivo de origem com `O_NOFOLLOW`, compara a identidade do arquivo aberto com a inspeção anterior e verifica metadados antes/depois da leitura. Corridas por substituição de diretórios-pai e modificações in-place que escapem das verificações de metadados continuam sendo riscos residuais de processo local; a importação não é snapshot do filesystem.
- Atualizações do registro usam `File::lock` da biblioteca padrão Rust 1.89, substituindo a implementação anterior exclusiva de Unix. Isso utiliza os backends Unix e Windows da biblioteca padrão. O teste E2E de registros concorrentes deixou de ser restrito a Unix e pode executar em todas as plataformas; a validação de runtime em Windows/macOS ainda não foi realizada.
- A exportação sincroniza o conteúdo dos arquivos copiados e a árvore de diretórios preparada antes da publicação; depois sincroniza o diretório-pai no Unix. A criação de instâncias e projetos sincroniza seus diretórios preparados e o pai no Unix. A sincronização de diretórios é explicitamente no-op em plataformas não Unix; portanto, não se promete durabilidade contra queda de energia nesses alvos.

Os testes locais também confirmaram: a execução atual de `cargo test --all-targets` passou com 194 aprovados, 0 falhas e 1 ignorado; as verificações de formatação e diff passaram. A auditoria de dependências foi repetida contra o lockfile atual, depois das alterações de recuperação e bloqueio MCP por journal pendente. `cargo audit` carregou uma base com 1.691 advisories e examinou 130 dependências crate sem reportar advisory. `cargo deny check` passou nas quatro verificações (`advisories`, `bans`, `licenses` e `sources`). Foram reportados cinco avisos de pacotes duplicados, todos transitivos: `getrandom` 0.3.4/0.4.4, `r-efi` 5.3.0/7.2.0, `syn` 2.0.119/3.0.10, `windows-link` 0.2.1/0.101.0 e `windows-sys` 0.61.2/0.101.0. A árvore de dependências `--target all` rastreia `r-efi` 5.3.0 por `getrandom` 0.3.4 até `jsonschema`; `r-efi` 7.2.0 aparece por `getrandom` 0.4.4 a partir de `ahash`, `tempfile` e `uuid`. Nenhuma das versões de `r-efi` apareceu nas árvores consultadas separadamente para Linux ou `x86_64-unknown-uefi`. São dependências transitivas condicionais por alvo; não foi forçada unificação nem adicionada exceção ao deny. A verificação de licenças passou com a allowlist existente e a exceção MIT-0 para `borrow-or-share`. `cargo build --release --all-targets` passou no HEAD final candidato `035ec84aa56201b6695e00c0395e6ab8c3e89363`. A instalação isolada 1.0.0, a varredura de links Markdown (100 arquivos/134 links/0 problemas) e as verificações MCP Inspector são anteriores às alterações mais recentes de recuperação e bloqueio MCP por journal pendente e ainda não foram repetidas no HEAD atual. O MCP Inspector também não foi executado novamente depois dessas alterações. Nenhum resultado de CI é alegado.

## Propriedades de segurança e limitações residuais

- A instalação da importação ocorre arquivo por arquivo, sem sobrescrita, e não é globalmente atômica para uma árvore com vários arquivos. O journal versão 2 registra o tamanho esperado e o resumo SHA-256 de cada payload. A recuperação verifica esses valores antes da instalação. Se um payload preparado estiver ausente, seu destino só é aceito se já for um arquivo regular que corresponda aos dois valores registrados; caso contrário, a recuperação para sem modificar os destinos. Destinos correspondentes são preservados, destinos ausentes são instalados após uma pré-verificação completa, e destinos conflitantes, simbólicos ou inseguros bloqueiam a recuperação sem serem sobrescritos. Uma instalação interrompida deixa o journal e a área de staging disponíveis para nova tentativa. O staging só é removido após a verificação dos destinos.
- As verificações de caminho da importação e do MCP rejeitam traversal estático e escapes por symlink. Verificações portáveis baseadas em caminhos não eliminam todas as corridas TOCTOU contra um processo local malicioso concorrente executado pelo mesmo usuário.
- A exportação verifica metadados da origem antes e depois de cada cópia, mas isso é detecção de mudanças, não snapshot do sistema de arquivos nem bloqueio. Um escritor concorrente pode produzir uma árvore de origem que não represente um único instante consistente, inclusive por mudanças que as verificações de metadados não detectem.
- Em Unix, a exportação percorre diretórios de origem relativamente a descritores retidos. O fallback não-Unix usa abertura baseada em caminhos e tem proteção mais fraca contra corridas de diretório/symlink. No Linux, a publicação fixa o diretório-pai do destino por descritor; fora do Linux, permanece uma limitação de corrida baseada em caminhos.
- A exportação exige que o diretório-pai do destino já exista e recusa destinos não vazios.
- A identificação de anexos é baseada em assinaturas e heurísticas, não em validação estrutural completa de imagens/PDF. A exportação preserva anexos regulares armazenados independentemente da allowlist de importação.
- Enquanto houver um journal de recuperação de importação pendente, os sete leitores de conteúdo MCP (`search_notes`, `list_projects`, `read_project_state`, `list_decisions`, `read_decision` e `recent_captures`, além de `read_note`) falham de forma fechada em vez de retornar conteúdo de uma árvore publicada parcialmente. `validate_instance` continua disponível para relatar a recuperação pendente. A detecção de segredos é heurística. Um cliente MCP autorizado pode ler e exfiltrar conteúdo ao qual tenha permissão. O MCP é somente leitura, local via stdio e expõe exatamente oito ferramentas de leitura; não é sandbox contra acesso ao shell ou outro processo executado pelo mesmo usuário.
- Linux é a única plataforma validada para esta candidata. A prova de runtime em Windows/macOS e a CI multiplataforma estão adiadas. A CI permanece pausada.

## Exclusões deliberadas

A Fase 6 não entrega repositório público, publicação no crates.io, ação sobre domínio, binários multiplataforma, promessa de suporte a Windows/macOS, commits ou pushes Git automáticos, sincronização hospedada, telemetria, IA embutida, embeddings, gerenciador de tarefas, ferramentas MCP de escrita ou serviço hospedado pelo Engcrate.

## Critérios restantes para o release

Este relatório registra a candidata da Fase 6/1.0; não declara o lançamento 1.0 nem encerra a fase. A documentação bilíngue foi revisada em cruzamento e corrigida nesta branch. Restam os seguintes critérios:

1. O HEAD candidato final `035ec84aa56201b6695e00c0395e6ab8c3e89363` passou em `cargo test --all-targets` (194 aprovados, 0 falhas, 1 ignorado), `cargo build --release --all-targets`, `cargo fmt --all -- --check` e `git diff --check`. `cargo audit` e `cargo deny check` passaram no estado anterior do lockfile; a alteração final apenas restringe a dependência direta `libc` aos alvos Unix e não modifica o lockfile.
2. A auditoria independente final aprovou a candidata para merge. O merge está autorizado, mas ainda não foi realizado. CI, tags, release e publicação permanecem expressamente não autorizados e exigem decisão separada.

A implementação de migração não é critério de lançamento.