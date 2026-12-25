# Relatório da Fase 0

Estado: aprovado na auditoria do Muçarelo e integrado à main. O PR #1 foi integrado por merge commit em 23/12/2026: 5eeda7e90ab9d2bdd2605f3539cccdf96ce7cbed. Os schemas atualizados, a fixture do registro, o validador e o spike FTS5 descartável passaram na matriz Linux/macOS/Windows da execução #23. O spike permanece em fts5-spike/ como evidência de viabilidade explicitamente descartável; não é código de produto e não foi reutilizado pelo núcleo da Fase 1.

## Entregas

- Contratos de produto, formato de conteúdo, CLI, MCP e compatibilidade.
- Schemas JSON para frontmatter Markdown, marcador da instância e registro local de instâncias.
- Fixtures fictícias cobrindo os oito tipos de documento e exemplo de registro com múltiplas instâncias.
- Seis ADRs e modelo de ameaças.
- Spike descartável Rust/SQLite FTS5 e matriz GitHub Actions para Linux, macOS e Windows.
- Validador CI para schemas, frontmatter, cobertura de fixtures, consistência do registro e links Markdown relativos.
- Visão geral e resumo da especificação em português. A documentação em português não era tradução completa de todos os documentos normativos; consulte a lista histórica de traduções abaixo.

## Decisões de produto fechadas nesta revisão

### Captura

A captura é um fluxo sem classificação e deve levar menos de um minuto. O usuário digita somente o corpo da nota. A CLI gera o frontmatter completo: schema_version 1, type capture, UUID, timestamps de criação/atualização UTC RFC3339 e título derivado da primeira linha não vazia do corpo. O corpo é preservado e o arquivo gerado é salvo em inbox/ com nome estável em kebab-case. O fluxo não pode perguntar tipo, projeto, coleção, tags, título ou datas.

### Metadados e seleção de instâncias

Cada raiz contém .engcrate/instance.json; a localização do marcador define a raiz e o marcador carrega identidade UUID sem caminho absoluto. O registro local da máquina fica fora do vault e do Git. Caminhos por plataforma, schema do registro, comandos de registro/listagem/seleção e precedência determinística de descoberta são normativos em docs/en/specification.md e docs/en/commands.md. O schema e a fixture fictícia do registro são validados pelo validador da Fase 0.

## Cobertura da documentação em português na Fase 0

Na conclusão da Fase 0, os documentos em português eram somente visão geral e resumo, não tradução integral. A lista normativa original era:

- docs/en/format.md
- docs/en/commands.md
- docs/en/mcp-contract.md
- docs/en/compatibility.md
- docs/en/threat-model.md
- docs/en/adr/0001-*.md até 0006-*.md
- docs/en/phase-0-report.md

Essa lista é histórica. A tradução foi executada na Fase 5; o inventário atual está no índice de documentação em português. A revisão cruzada técnica EN/PT-BR foi concluída na Fase 5; o resultado está registrado no relatório da Fase 5.

## Procedimento do spike e validação

A partir de fts5-spike/: executar cargo run e depois cargo test. O executável cria uma tabela FTS5 em memória, insere texto fictício em português/inglês, verifica que cafe encontra Café e verifica um termo inglês. O workflow .github/workflows/phase-0-fts5.yml roda em ubuntu-latest, macos-latest e windows-latest e envia artefatos de saída de teste por plataforma.

## Evidências da última validação

Matriz completa bem-sucedida: GitHub Actions execução #23, head e1254b2e166333c4f82a8f12470cdadbc4a86b0c. Os três jobs terminaram com sucesso.

Saída do validador nas três plataformas:

    Validated 8 Markdown fixtures against schemas/document.schema.json
    Validated instance metadata against schemas/instance.schema.json
    Validated local instance registry against schemas/registry.schema.json
    Resolved 2 relative Markdown links inside the fixture root

Smoke FTS5 em Linux, macOS e Windows:

    SQLite FTS5 available: yes
    Accent-insensitive Portuguese query: PASS
    English full-text query: PASS
    SQLite version: 3.46.0

Teste unitário Rust em cada plataforma: 1 aprovado; 0 falhas. A formatação Rust também passou. A execução valida o novo schema do registro, a fixture de múltiplas instâncias e as verificações do validador, além do spike já existente. O teste rodou no commit e1254b2; commits posteriores nessa branch alteraram somente documentação.

Artefatos:
- Linux: https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17687904464
- macOS: https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17688602318
- Windows: https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17688453406

Matriz anterior bem-sucedida: execução #13. Falhas anteriores permanecem no histórico do workflow: execuções iniciais revelaram diferenças de rustfmt; depois, a validação das fixtures encontrou um link relativo incorreto. Ambos foram corrigidos antes da execução #13 e a execução atualizada #23 passou.

## Checklist de aceitação

- [x] Escopo, princípios e não objetivos do produto documentados.
- [x] Comportamento de captura automática sem classificação especificado.
- [x] Localização e identidade do marcador de instância especificadas.
- [x] Localização e schema do registro local especificados.
- [x] Precedência de instância ativa e comandos de seleção múltipla especificados.
- [x] Modelo de ameaças e riscos residuais documentados.
- [x] Exemplos fictícios cobrem os oito tipos de documento.
- [x] Schema do registro, fixture e validador passaram na CI Linux/macOS/Windows da época.
- [x] Spike FTS5 passou na CI Linux/macOS/Windows da época.
- [x] Tradução portuguesa dos documentos normativos ainda não estava concluída na Fase 0. A tradução e a revisão cruzada técnica posteriores foram concluídas na Fase 5, conforme registrado no relatório dessa fase.
- [ ] Reserva do nome no crates.io e verificação manual do domínio .com.br são pré-requisitos de eventual distribuição pública futura; não são exigências do beta privado Linux atual.

## Decisões e justificativas

- rusqlite com SQLite incorporada foi selecionada somente para o spike; a dependência de produção ainda não estava aprovada naquele momento.
- unicode61 remove_diacritics 2 foi selecionado para a verificação de viabilidade porque a busca sem acento em português é necessária.
- Limites exatos de tipo/tamanho de anexos e limite de aviso de crescimento permaneceram em aberto para ADR antes da implementação; nenhum padrão arbitrário foi inventado.

## Riscos e exclusões

- O spike não comprova ranking/recall@10 da busca, latência com 10 mil notas nem ciclo de vida do índice de produção.
- Licença/manutenção de dependências precisariam ser reavaliadas antes da adoção no produto.
- Reserva do nome no registro de crates e verificação manual do domínio .com.br permanecem pré-requisitos de eventual distribuição pública futura, fora do beta privado Linux atual.
- Nenhum código de CLI, motor do vault, servidor MCP, importador, exportador, gerenciador de tarefas, integração de IA ou banco de dados do produto foi escrito.
- Não há notas pessoais, dados de clientes, segredos ou conteúdo real de projetos.
- O spike FTS5 permanece explicitamente descartável após a aceitação da viabilidade. Não deve ser tratado como código do produto nem incorporado ao núcleo; sua remoção pode ser tratada como limpeza isolada.

## Histórico de execução da CI

O aviso do workflow sobre actions/upload-artifact@v5 foi corrigido para @v6. O workflow atualizado foi exercitado pela execução #23; os três jobs de plataforma terminaram com sucesso.

## Decisões posteriores

Este relatório preserva o estado histórico da Fase 0. As decisões posteriores sobre dependências, MCP e beta Linux prevalecem sobre descrições históricas deste documento. A ADR 0008 define a sequência atual: beta privado Linux primeiro, uso real aprovado pelo responsável e decisão futura separada sobre abertura pública e validação multiplataforma.
