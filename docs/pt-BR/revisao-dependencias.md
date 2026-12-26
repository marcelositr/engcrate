# Revisão de dependências: linha de base do beta privado Linux e candidata 1.0

Estado: as seções anteriores ao **Inventário de dependências da candidata 1.0** são um registro histórico do lockfile do beta privado 0.2 e de suas medições. Não representam o inventário atual da versão 1.0. O inventário candidato ao final deste documento é a referência autoritativa para `fix/import-recovery-roll-forward`. Continua pendente uma verificação documental/fonte do `r-efi` antes de qualquer distribuição futura fora do Linux.

## Dependências diretas

| Dependência | Uso no produto | Decisão |
|---|---|---|
| jsonschema | Validação em runtime dos schemas Draft 2020-12 versionados para documentos, marcadores de instância e dados do registro. | Manter. Recursos padrão estão desabilitados. Sua função em runtime e a árvore de dependências resolvida foram inspecionadas. |
| serde / serde_json | Metadados tipados, registro e contratos JSON da CLI/MCP. | Manter. |
| serde_yaml_ng | Parsing do frontmatter YAML. | Manter. |
| rusqlite 0.40.2 com SQLite incorporada | Índice de busca FTS5 derivado. | Manter conforme ADR 0007; versão exata fixada. |
| tempfile | Arquivo temporário seguro para o editor na captura interativa, além de diretórios de staging no mesmo filesystem para criação atômica de projetos e inicialização de instâncias. | Manter como dependência de produção. É usado por três fluxos de runtime, não somente por testes. |
| time | Timestamps UTC RFC3339. | Manter. |
| uuid | Identificadores estáveis de instâncias/documentos. | Manter. |

A Fase 5 não introduz nova dependência de runtime.

## Revisão de uso do tempfile

A CLI de produção importa `tempfile::Builder` em `src/main.rs`. Ele cria:
- um arquivo Markdown temporário para o editor configurado durante a captura interativa;
- um diretório temporário ao lado do diretório projects para publicar uma árvore completa de projeto com rename no mesmo filesystem; e
- um diretório temporário ao lado do destino da instância para publicar a instância completa com rename no mesmo filesystem.

Os três são operações de runtime. Portanto, a dependência permanece em `[dependencies]`. O código existente de escrita atômica e a proteção contra sobrescrita continuam sendo controles separados; esta revisão não afirma que tempfile, sozinho, torna atômica toda operação do sistema de arquivos.

## Footprint do jsonschema

O lockfile resolve **115 pacotes**, incluindo pacotes específicos de alvos. O Cargo metadata informa uma expressão de licença para todos os 115 pacotes e nenhum com o campo `license` ausente.

A árvore de dependências Linux confirma que `jsonschema 0.63.2` é uma dependência direta de runtime. Ele é necessário para validar os schemas normativos Draft 2020-12 do produto. `Cargo.toml` desabilita seus recursos padrão. A árvore reversa também mostra dependências transitivas, incluindo `referencing`, `jsonschema-value`, `ahash` e crates utilitários compartilhados. A inspeção da árvore de recursos foi executada; ela não fornece uma medição controlada da contribuição de jsonschema ao tamanho do binário.

Artefatos medidos do beta Linux:
- Instalação a partir de um Cargo home temporário vazio, usando a branch Git privada: **7 min 52 s** no total, incluindo download de **91 crates / 16,2 MiB** e compilação. É uma medição de instalação, não a duração isolada de um build limpo.
- Executável Release: **13.454.224 bytes** (aproximadamente **12,83 MiB**).
- Um build Release local posterior terminou incrementalmente em cerca de **0,226 s**; foi um build sem trabalho novo/incremental e não é apresentado como tempo de build limpo.

Não afirmar delta de binário atribuível somente a jsonschema: não foi realizado build de comparação controlado.

## Inventário de licenças

O inventário resolvido via Cargo metadata contém **115 pacotes; 115 têm expressões SPDX declaradas e 0 estão sem o campo de metadados**. Isso confirma a completude dos metadados, mas não comprova, por si só, a compatibilidade jurídica de todos os pacotes redistribuídos.

Resultados selecionados do inventário e da inspeção local das fontes no registry:

| Pacote | Licença declarada | Inspeção |
|---|---|---|
| `jsonschema 0.63.2` | MIT | Arquivo de licença MIT presente. |
| `tempfile 3.27.0` | MIT OR Apache-2.0 | Arquivos de licença MIT e Apache presentes. |
| `libsqlite3-sys 0.38.2` | MIT | Licença declarada registrada. |
| `foldhash 0.2.0` | Zlib | Arquivo de licença presente; usado por `serde_yaml_ng` e `jsonschema`. |
| `unicode-ident 1.0.27` | (MIT OR Apache-2.0) AND Unicode-3.0 | Arquivos MIT, Apache e Unicode presentes; a condição Unicode-3.0 deve permanecer visível na revisão de redistribuição. |
| `borrow-or-share 0.2.4` | MIT-0 | Arquivo de licença presente. |
| `ryu 1.0.23` | Apache-2.0 OR BSL-1.0 | Textos de licença Apache e Boost/BSL presentes. |
| `windows-link 0.2.1`, `0.101.0` | MIT OR Apache-2.0 | Ambas as versões são específicas de alvo; os dois diretórios contêm textos de licença MIT e Apache. |
| `r-efi 5.3.0`, `7.2.0` | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Específicos de alvo via `getrandom`; nenhum dos diretórios baixados contém arquivo de texto de licença. |

A árvore de dependências com `--target all` identifica os caminhos exatos: `r-efi 5.3.0` é alcançado por `getrandom 0.3.4`, vindo de `jsonschema`; `r-efi 7.2.0` é alcançado por `getrandom 0.4.4`, vindo de `ahash` (usado por `jsonschema`), `tempfile` e `uuid`. `windows-link 0.2.1` é alcançado por `windows-sys 0.61.2` (incluindo os caminhos de `parking_lot_core` e `rustix`); `windows-link 0.101.0` é alcançado por `windows-sys 0.101.0` via `rustix`/`tempfile`. Esses pacotes não aparecem na árvore padrão do alvo Linux, mas permanecem no inventário completo do lockfile para todos os alvos.

A expressão SPDX do `r-efi` oferece alternativas permissivas (MIT ou Apache-2.0), mas o pacote-fonte inspecionado localmente não contém o texto correspondente das licenças. Isso **não bloqueia o beta privado Linux**. Antes de qualquer distribuição de binários fora do Linux, inspecionar a fonte/pacote upstream e confirmar que os textos e avisos de licença necessários serão incluídos. Não tratar a expressão SPDX declarada, sozinha, como prova de que o empacotamento para redistribuição está completo.

Outras expressões revisadas incluem combinações permissivas MIT/Apache, Apache-2.0, Zlib, BSL-1.0, MIT-0, Unlicense OR MIT e alternativas Apache-2.0 WITH LLVM-exception. O inventário de metadados gerado permanece como base para a revisão pacote a pacote dos avisos; este documento não constitui parecer jurídico.

## Aceitação

- [x] Uso de `tempfile` em produção rastreado a três fluxos de runtime; manter como dependência de produção.
- [x] Finalidade de runtime do `jsonschema` e recursos padrão desabilitados documentados.
- [x] Cargo.lock versionado e versão do pacote alinhada a `0.2.0-beta.1`.
- [x] Árvores Linux de dependências normais e de recursos inspecionadas.
- [x] Instalação em Cargo home vazio concluída; tempo decorrido e volume de crates baixados registrados.
- [x] Tamanho em bytes do executável Release Linux registrado.
- [x] Inventário Cargo metadata gerado: 115 pacotes, 0 expressões de licença ausentes.
- [x] Expressões selecionadas de licenças diretas/transitivas e textos disponíveis inspecionados.
- [ ] Empacotamento dos textos/avisos de licença upstream do `r-efi` confirmado antes de qualquer distribuição fora do Linux.
- [x] Build Release limpo medido após `cargo clean`: **6 min 05 s (365,177 s)**.

## Inventário de dependências da candidata 1.0

Esta seção substitui as versões do beta acima para a branch candidata 1.0 `fix/import-recovery-roll-forward`. O inventário de 115 pacotes e suas medições de footprint anteriores são evidências históricas do lockfile do beta 0.2; não representam o inventário atual da versão 1.0.

| Dependência | Resolução da candidata 1.0 | Uso no produto |
|---|---:|---|
| `jsonschema` | 0.63.2 | Validação em runtime dos schemas Draft 2020-12. |
| `serde` / `serde_json` | linha 1.0 | Metadados tipados e contratos JSON; `serde_json::Value` continua sendo a representação interna dos metadados. |
| `serde-saphyr` | 3.2.0 | Parsing e serialização do frontmatter YAML. |
| `rusqlite` | 0.41.0 | Índice SQLite FTS5 derivado. |
| `libsqlite3-sys` | 0.39.1 | Implementação SQLite incorporada resolvida por rusqlite. |
| `tempfile` | 3.27.0 | Arquivos temporários do editor e staging no mesmo filesystem. |
| `libc` | linha 0.2, somente alvos Unix | Primitivas Unix de filesystem e processo; o lock multiplataforma do registro usa o bloqueio de arquivos da biblioteca padrão. |
| `time` | linha 0.3 | Timestamps UTC RFC3339. |
| `uuid` | 1.20 | Identificadores estáveis de instâncias/documentos. |

A candidata declara Rust 1.89 como MSRV. `serde_yaml_ng` e `unsafe-libyaml` não fazem mais parte da árvore de dependências. A execução final de `cargo audit` carregou uma base com 1.691 advisories e examinou 130 dependências crate sem reportar advisory. O lockfile não foi alterado pelo escopo final da dependência direta `libc` para alvos Unix. A contagem atual de pacotes do `cargo metadata` não foi medida novamente para este relatório final; portanto, nenhuma nova contagem total de pacotes é afirmada. O inventário completo de metadados SPDX/licenças da candidata e os resultados da política local cargo-deny estão registrados na seção abaixo.

Consulte a [ADR 0011](adr/0011-atualizacao-dependencias-1.0.md) para a decisão e seu escopo. O conjunto exato de dependências candidato foi compilado e testado no Linux; as verificações de runtime e empacotamento em Windows/macOS continuam adiadas conforme a ADR 0008.

## Política de dependências da candidata 1.0 e verificação local

O `deny.toml` usado na candidata 1.0 permanece como arquivo local não rastreado e intencionalmente não incluído no repositório. Isso é uma dívida de reprodutibilidade/documentação, não uma afirmação de que o repositório contém o arquivo de política. A verificação local foi feita com cargo-deny 0.22.3. A política inclui dependências de desenvolvimento e usa uma allowlist explícita de licenças:

- MIT
- Apache-2.0
- Apache-2.0 WITH LLVM-exception
- BSD-2-Clause
- BSD-3-Clause
- Unicode-3.0
- Zlib
- Unlicense

A única exceção específica da candidata é para `borrow-or-share 0.2.4`, que declara MIT-0. MIT-0 não é permitido globalmente. O aviso de licença upstream desse pacote também oferece uma dedicação ao domínio público/alternativa CC0 e licenciamento duplo independente MIT/Apache-2.0; a exceção fica restrita ao pacote e à versão resolvidos neste lockfile.

O Cargo metadata do lockfile candidato informa 123 entradas de pacotes: o pacote do workspace mais 122 pacotes externos. Todos os 122 pacotes externos declaram metadados de licença; nenhum está sem o campo `license`. Esse inventário de metadados é separado da revisão jurídica dos textos de licença e dos avisos necessários para redistribuição.

Comandos exatos executados localmente e resultados:

- `cargo audit`: código de saída 0; a base continha 1.691 advisories e 130 dependências crate foram examinadas sem findings.
- `cargo deny check licenses`: aprovado.
- `cargo deny check`: advisories, bans, licenses e sources aprovados. Permanecem visíveis cinco avisos de pacotes duplicados transitivos, listados acima.

A política do `deny.toml` local usa `confidence-threshold = 0.8`, `include-dev = true` e `unused-allowed-license = "deny"`; a allowlist é MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, Unicode-3.0, Zlib e Unlicense. A única exceção específica de versão é `borrow-or-share 0.2.4` com MIT-0. O arquivo em si não é versionado, portanto esses resultados dependem da configuração local do responsável. Permanece uma dívida de reprodutibilidade: versionar essa política em alteração aprovada separadamente ou preservar seu texto exato no projeto antes de depender dela em futuros critérios de release.

A verificação completa do cargo-deny apresenta cinco avisos de pacotes duplicados: `getrandom` (0.3.4/0.4.4), `r-efi` (5.3.0/7.2.0), `syn` (2.0.119/3.0.10), `windows-link` (0.2.1/0.101.0) e `windows-sys` (0.61.2/0.101.0). São dependências transitivas, surgem de caminhos e requisitos de versão distintos e permanecem como avisos visíveis, sem supressão ou unificação forçada. As verificações não classificam essas duplicidades como bans ou vulnerabilidades.

Esses resultados foram obtidos localmente pelo responsável; a CI foi intencionalmente ignorada nesta auditoria. O build Release e a suíte completa da candidata final foram repetidos após a última alteração de código; consulte o relatório bilíngue da Fase 6. A revisão pendente dos textos/avisos de licença upstream do `r-efi` continua obrigatória antes de qualquer distribuição de binários fora do Linux. Este documento registra metadados de dependências e resultados de ferramentas, não constitui parecer jurídico.
