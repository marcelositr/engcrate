# Relatório da Fase 5: beta privado Linux

Data: 2026-12-25  
Versão do produto: `0.2.0-beta.1`  
Branch: `phase-5-private-beta-linux`  
Estado: **PRONTO PARA AVALIAÇÃO PRIVADA DE USO DIÁRIO PELO DONO; FASE AINDA NÃO ENCERRADA**

## Escopo e entregas

A Fase 5 prepara um beta privado Linux sem publicar o repositório, ativar CI, adicionar dependências de runtime ou prometer suporte a Windows/macOS.

Entregas nesta branch:

- Guia de instalação Linux a partir de um Cargo home limpo, instalação pelo Git privado, instalação de checkout local e build release.
- Guia de primeiro uso cobrindo inicialização, captura, projetos, decisões, busca, validação, doctor, recuperação do registro, configuração MCP e sincronização manual por Git.
- Versão beta privada `0.2.0-beta.1` e changelogs bilíngues.
- Arquivos de contribuição, conduta, segurança, suporte, templates de issues e pull requests preparados, sem publicação.
- Equivalentes em português para a documentação normativa de formato, comandos, MCP, compatibilidade, modelo de ameaças, ADRs e relatórios de fases, com as exceções documentadas na visão geral em português.
- Revisão de dependências, incluindo a justificativa de runtime para `tempfile`, a função e configuração de recursos de `jsonschema`, o inventário de metadados de licença dos 115 pacotes do Cargo e o footprint Linux medido.
- Comando explícito de recuperação do registro e tratamento fail-closed para caminhos de registro inacessíveis, ausentes, inválidos, symlinks e arquivos que não sejam regulares.

Nenhuma nova dependência de runtime foi introduzida. O repositório continua privado. A CI do GitHub Actions continua pausada e não foi executada.

## Evidências de verificação Linux

O dono executou a suíte local completa no Linux:

| Verificação | Resultado |
|---|---:|
| Testes unitários | 32 aprovados |
| CLI E2E | 20 aprovados |
| Testes golden | 4 aprovados |
| MCP E2E | 13 aprovados |
| Search E2E | 2 aprovados, 1 ignorado (benchmark manual de 10.000 notas) |
| Write-confinement E2E | 1 aprovado |
| **Total** | **72 aprovados, 0 falhas, 1 ignorado** |
| `cargo fmt --all -- --check` | Aprovado |
| `cargo build --release --locked` | Aprovado; execução registrada em 55,09 s |
| `git diff --check` | Aprovado |

O teste de instalação limpa usou um Cargo home temporário vazio e instalou a partir da branch Git privada. Terminou em **7 min 52 s**, incluindo o download de **91 crates / 16,2 MiB**. Esse é o tempo total de instalação, não uma medição isolada de build limpo. O binário instalado informou `Engcrate 0.2.0-beta.1`, formato de conteúdo 1 e schema do índice 2.

### Fluxo de primeiro uso

Uma instância descartável foi inicializada e exercitada com captura, criação de projeto, criação de decisão, busca, status do projeto, validação e doctor. O caminho de captura pelo editor interativo também foi testado com sucesso:

- A captura criou `inbox/2026-12-25-teste-de-captura-interativa-do-engcrate.md`.
- A validação verificou quatro arquivos Markdown e passou.
- A busca pela CLI retornou a captura criada.

Nenhuma nota pessoal foi colocada no repositório do produto ou nas fixtures de teste.

### Verificação com cliente MCP externo

A CLI oficial do MCP Inspector foi usada como cliente MCP externo contra o binário beta instalado, via stdio, selecionando a era moderna do protocolo.

- `tools/list` descobriu exatamente as oito ferramentas somente leitura documentadas.
- `tools/list --strict` reportou **0 erros e 2 avisos de portabilidade**.
- `tools/call` invocou `search_notes` com sucesso e retornou a captura interativa como conteúdo estruturado.
- As anotações das ferramentas indicaram comportamento somente leitura, não destrutivo, idempotente e sem acesso open-world.

Os dois avisos do Inspector tratam de unions anuláveis de JSON Schema em `search_notes.project` e `search_notes.types`. Os schemas são JSON Schema válidos. Os avisos descrevem portabilidade para clientes que aceitam apenas um dialeto mais restrito, com um único `type`; não são falhas de protocolo ou de execução. O contrato não foi enfraquecido nem alterado para silenciar os avisos.

## Revisão do tratamento de falhas do registro

A revisão do código confirmou que o carregamento do registro trata somente `NotFound` de `symlink_metadata` como registro ausente. Outros erros de inspeção falham; erros de leitura também falham. O doctor informa conservadoramente que o registro existe quando a inspeção falha. A recuperação exige um arquivo existente, regular, não-symlink, cujos bytes possam ser lidos mas falhem no parsing/validação do registro. Recusa registro ausente, válido, symlink, diretório ou ilegível. O backup é exclusivo e byte a byte; o registro é relido antes da substituição atômica para detectar alterações concorrentes.

A suíte E2E Linux contém um caso de symlink quebrado no registro e passou. Um E2E separado com diretório pai inacessível não foi executado; esse caminho está coberto pelo tratamento de erros revisado, mas não é declarado como exercitado diretamente.

## Limites de dependências e distribuição

- `tempfile` permanece como dependência de produção porque a captura interativa e o staging atômico de projetos o utilizam em runtime.
- `jsonschema` permanece como dependência direta de runtime para validação Draft 2020-12; seus recursos padrão estão desabilitados.
- O Cargo metadata informou 115 pacotes no lockfile com expressões de licença declaradas e nenhum sem o campo de metadados.
- O executável Linux Release mediu 13.454.224 bytes (aproximadamente 12,83 MiB).
- A duração de um build Release limpo e isolado não foi medida; os 55,09 s registrados não devem ser apresentados como benchmark controlado de build limpo.
- Os diretórios baixados de `r-efi` não continham textos de licença, apesar das alternativas SPDX declaradas. Isso não bloqueia o beta atual, exclusivo Linux; os textos e avisos de licença upstream devem ser verificados antes de qualquer futura distribuição de binários fora do Linux.

## Plataformas, privacidade e estado de release

- Linux é a única plataforma oferecida e validada neste beta privado.
- Testes de runtime Windows/macOS, CI multiplataforma e binários dessas plataformas continuam adiados.
- O repositório permanece privado; não houve release público, publicação no crates.io ou ação sobre domínio.
- A CI permaneceu pausada; nenhum workflow foi executado.
- A sincronização Git continua manual. O Engcrate não faz commit nem push em nome do dono.
- O MCP continua local via stdio e somente leitura.

## Limite restante para aceite

A preparação técnica e as verificações Linux documentadas são suficientes para iniciar a avaliação privada de uso diário pelo dono. Esta documentação **não declara a Fase 5 encerrada**: o encerramento depende do uso do beta em trabalho real e da aprovação explícita do dono sobre essa experiência.

O tempo de build limpo, o E2E direto de diretório pai inacessível e a revisão de redistribuição do `r-efi` permanecem como limitações registradas. Esta última só é relevante antes de uma futura distribuição fora do Linux; nada disso é apresentado silenciosamente como concluído.
