# Relatório da Fase 6: importação Markdown e exportação independente

Data: 2026-12-25  
Branch: `phase-6-1.0`  
Versão do produto durante a auditoria: `0.2.0-beta.1`  
Estado: **CANDIDATA TÉCNICA DOCUMENTADA; CRITÉRIOS DE LANÇAMENTO 1.0 AINDA NÃO ENCERRADOS**

## Escopo e decisões

A Fase 6 adiciona importação genérica de Markdown e vaults Obsidian, exportação independente de Markdown e anexos, salvaguardas de compatibilidade, testes hostis e documentação bilíngue para o release.

O critério de migração foi explicitamente retirado do aceite da Fase 6 e da versão 1.0 com aprovação do dono. Os formatos de instância e documento continuam na versão 1; não existe transição de conteúdo entre uma versão de origem e outra de destino. O índice de busca SQLite é derivado e reconstruível. Uma futura mudança incompatível de formato deverá entregar um projeto real de migração, dry-run, relatório e diff por arquivo, backup recuperável, aplicação atômica, verificação e rollback antes de lançar esse formato. Não existe comando `upgrade` fictício.

A candidata permanece na branch privada `phase-6-1.0`. Ela ainda não foi integrada à `main`. O repositório continua privado e a CI do GitHub Actions permanece pausada por decisão explícita do dono.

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
- Usa staging e journal de recuperação para rollback controlado. A árvore de origem permanece somente leitura.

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

O dono executou a suíte local de validação no Linux após atualizar para o commit `0c1149c`:

| Verificação | Resultado |
|---|---:|
| Testes unitários | 82 aprovados |
| CLI E2E | 31 aprovados |
| Testes golden | 4 aprovados |
| Import E2E | 17 aprovados |
| MCP E2E | 18 aprovados |
| Search E2E | 2 aprovados, 1 ignorado (benchmark manual de 10 mil notas) |
| Write-confinement E2E | 1 aprovado |
| **Total** | **155 aprovados, 0 falhas, 1 ignorado** |
| `cargo fmt --all -- --check` | Aprovado |
| `git diff --check` | Aprovado |

O commit posterior `a4d83c4` alterou somente `docs/en/threat-model.md`. O dono fez o pull com sucesso e informou que `git status --short` não produziu saída. Não foi necessário novo build para essa alteração exclusivamente documental. Nenhum resultado de CI é alegado.

## Propriedades de segurança e limitações residuais

- A instalação da importação ocorre arquivo por arquivo, sem sobrescrita, e não é globalmente atômica para uma árvore com vários arquivos. Se o processo parar depois de instalar um destino, mas antes de registrá-lo no journal, a recuperação não consegue provar a propriedade e deixa o arquivo para inspeção manual. A recuperação remove somente arquivos registrados como instalados cujo conteúdo ainda corresponda ao payload preparado; arquivos alterados ou não reconhecidos são preservados.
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

Este relatório registra a candidata da Fase 6; não declara o lançamento 1.0 nem encerra a fase. A revisão final de consistência documental bilíngue dos documentos centrais da Fase 6 foi concluída, e os links internos revisados resolvem corretamente. Restam os seguintes critérios:

1. Atualizar de forma coerente os metadados da versão do produto e o lockfile para a candidata 1.0 aprovada, sem alterar desnecessariamente as versões dos formatos de conteúdo ou do índice.
2. Reexecutar as verificações locais de formatação, testes e diff do dono após qualquer alteração que não seja exclusivamente documental; não declarar resultados que não foram executados.
3. Obter o aceite explícito do dono antes de integrar a branch à `main` ou executar qualquer ação de release/publicação.

A implementação de migração não é critério de lançamento.