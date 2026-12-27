# Registro de instalação limpa e validação Linux

Data: 2026-12-27  
Versão do produto: `1.0.0-beta.1`  
Referência testada: `main`, tag `v1.0.0-beta.1`, commit `baf32a0`  
Ambiente: Debian 13 (Chromebook Crostini), x86_64  
Instância utilizada: `~/Engcrate-lab`  
UUID da instância: `7e19af4a-a029-4584-a612-1d64a6787030`

## Objetivo e limites das evidências

Este registro preserva o roteiro de instalação limpa e os resultados de validação manual realizados pelo responsável, para que o trabalho não precise ser repetido apenas para recuperar suas conclusões.

Os resultados são de uma execução local em um único ambiente Debian 13. Não são resultados de CI, auditoria formal de segurança nem prova de suporte a outras distribuições Linux ou sistemas operacionais. A CI do GitHub Actions não foi executada por decisão explícita do responsável.

Os comandos e resultados abaixo registram o que foi efetivamente executado. Um comando citado apenas como possibilidade futura não deve ser interpretado como teste realizado.

## Ambiente e instalação

O container Debian 13 recebeu os pacotes básicos:

```sh
sudo apt update
sudo apt install git curl ca-certificates build-essential pkg-config
```

O Rust foi instalado pela distribuição oficial rustup. A toolchain testada foi:

- `rustc 1.101.0 (4fe83d837 2026-12-22)`
- `cargo 1.101.0 (6b5fa4792 2026-12-16)`
- Host: `x86_64-unknown-linux-gnu`

O MSRV declarado pelo projeto é Rust 1.89; portanto, a toolchain testada é mais nova que o mínimo exigido.

O GitHub CLI foi instalado pelos pacotes Debian e autenticado via HTTPS. Nenhuma chave SSH foi configurada ou necessária para este checkout.

O repositório foi clonado via HTTPS:

```sh
git clone https://github.com/marcelositr/engcrate.git
cd engcrate
```

Estado inicial do checkout:

- Branch: `main`
- Commit: `baf32a0`
- Tag: `v1.0.0-beta.1`
- Working tree: limpa
- Branch local sincronizada com `origin/main`

## Compilação, testes e instalação

Compilação Release:

```sh
cargo build --release --locked
```

Resultado: aprovado. O executável gerado em `target/release/engcrate` tinha aproximadamente 15 MB.

Suíte automatizada:

```sh
cargo test --locked --all-targets
```

Resultado: **195 aprovados, 0 falhas, 1 ignorado** (196 testes listados). O teste ignorado é o benchmark manual com 10 mil notas.

A validação de páginas man do Makefile inicialmente não pôde ser executada porque `mandoc` e `groff` não estavam instalados. Após instalar `mandoc`:

```sh
sudo apt install mandoc
make check-man
```

O comando executou, mas terminou com falha: 23 avisos STYLE por linhas acima de 80 bytes em `man/man1/engcrate.1`, além de um aviso de data: `cannot parse date, using it verbatim: TH December 2026`. Esses achados foram preservados; não foram ocultados nem corrigidos durante o experimento de instalação limpa.

A instalação do executável e das 12 páginas man foi concluída:

```sh
sudo make install
```

O executável foi instalado em `/usr/local/bin/engcrate`. O comando `engcrate --version` não é suportado; use `engcrate version`.

A primeira tentativa de consultar uma página man revelou que o comando `man` não estava instalado. O pacote `man-db` forneceu o leitor e seus pacotes auxiliares:

```sh
sudo apt install man-db
man engcrate
```

A página abriu automaticamente em português brasileiro no locale testado. `mandoc` é ferramenta de validação; `man-db`/`groff-base` são usados para consultar páginas man. Eles não são dependências de runtime do executável Engcrate.

## Roteiro funcional da CLI

Uma instância separada foi inicializada fora do checkout do produto:

```sh
engcrate version
engcrate init ~/Engcrate-lab
```

Versão informada: `1.0.0-beta.1`; formato de conteúdo: `1`; schema do índice: `2`.

O roteiro exercitou:

- `engcrate doctor` e `engcrate today` em uma instância recém-criada;
- captura por entrada padrão;
- indexação automática e busca textual bem-sucedida;
- criação de projeto e decisão;
- busca e validação com esses documentos presentes;
- remoção manual da captura e do projeto temporários usados no roteiro;
- reconstrução do índice e busca após a remoção;
- resolução da instância atual e diagnóstico do doctor.

Depois que o usuário removeu o diretório do registro local `~/.config/engcrate`, a instância continuou sendo resolvida pelo marcador ancestral mais próximo `.engcrate/instance.json`. O comando `engcrate doctor` informou que o registro estava ausente, mas que a instância resolvida estava saudável. Esse é um caminho de resolução observado, não uma recomendação para apagar o registro durante o uso normal.

A instância final manteve uma captura deliberada para os testes MCP:

`inbox/2026-12-27-teste-mcp-conteudo-real-leitura-e-fronteira-de-confianca.md`

Na verificação final, `engcrate validate --strict` passou e verificou um arquivo Markdown. A reconstrução do índice SQLite também foi concluída. O diretório da instância e o checkout do produto permaneceram separados.

## Protocolo MCP e testes funcionais

O servidor MCP foi iniciado com o caminho explícito da instância:

```sh
engcrate --instance "$HOME/Engcrate-lab" mcp
```

O servidor testado utiliza o contrato customizado de metadados `2026-07-28`. As requisições incluíram:

- `_meta.io.modelcontextprotocol/protocolVersion: "2026-07-28"`
- `_meta.io.modelcontextprotocol/clientCapabilities: {}`

O handshake convencional `initialize` não foi aceito na sondagem inicial. Após consultar a validação de requisições na implementação, os métodos suportados `server/discover` e `tools/list` funcionaram. Esse comportamento foi registrado como observado; clientes devem seguir o contrato MCP do Engcrate, sem presumir outro handshake.

Foram anunciadas exatamente oito ferramentas somente leitura:

1. `search_notes`
2. `read_note`
3. `list_projects`
4. `read_project_state`
5. `list_decisions`
6. `read_decision`
7. `validate_instance`
8. `recent_captures`

Todas foram anunciadas com `readOnlyHint: true`, `destructiveHint: false` e `openWorldHint: false`.

As chamadas funcionais foram exercitadas em uma instância vazia e em outra contendo uma captura real. Busca, leitura de nota, capturas recentes e validação da instância retornaram o conteúdo esperado ou resultados vazios. Consultas a dados de projeto removidos e caminhos inválidos retornaram erros controlados. As chamadas exercitadas terminaram com status de processo 0 e stderr vazio; erros de ferramenta foram representados nas respostas MCP com `isError: true`.

## Testes negativos de caminho e symlink no MCP

As entradas abaixo foram rejeitadas sem expor conteúdo externo à instância:

- traversal por diretório-pai: `../../etc/passwd`;
- caminho absoluto: `/etc/passwd`;
- traversal em caminho relativo à instância: `inbox/../.engcrate/instance.json`;
- traversal codificado e duplamente codificado em percentuais;
- traversal com barras invertidas;
- caminhos com unidade Windows e caminhos UNC;
- sintaxe de Alternate Data Stream;
- separadores repetidos e segmentos explícitos do diretório atual;
- caminho de nota inexistente;
- symlink dentro de `inbox/` apontando para arquivo fora da instância ativa.

O teste de symlink criou um arquivo temporário externo e um link simbólico dentro da instância, verificou que `read_note` rejeitou a saída da raiz e depois removeu os dois objetos temporários.

São verificações manuais direcionadas de regressão, não uma auditoria formal de segurança nem prova contra todas as condições de corrida ou todos os processos locais hostis possíveis.

## Estado final observado

- Executável instalado: `/usr/local/bin/engcrate`
- Versão instalada: `1.0.0-beta.1`
- Instância: `/home/marcelositr/Engcrate-lab`
- Seleção da instância: marcador ancestral mais próximo
- Registro: ausente; diagnóstico do schema válido; zero instâncias registradas
- `doctor`: saudável
- `validate --strict`: aprovado, um arquivo Markdown verificado
- Checkout do produto: `main`, commit `baf32a0`, limpo e sincronizado com `origin/main`
- CI: não executada, por decisão explícita do responsável

## Achados preservados para uma futura manutenção

1. `docs/en/first-use.md` ainda informa a versão `0.2.0-beta.1`; o produto testado é `1.0.0-beta.1`.
2. O README raiz e o changelog ainda contêm textos de pré-lançamento dizendo que a criação da tag/release está pendente, embora o checkout testado já contenha a tag `v1.0.0-beta.1` e o responsável tenha confirmado a publicação do pré-lançamento no GitHub. O estado desses textos precisa ser alinhado.
3. `make check-man` relata 23 avisos STYLE de linhas longas em `man/man1/engcrate.1` e um aviso de data não interpretada. Os diagnósticos exatos devem permanecer visíveis até que as páginas man sejam corrigidas deliberadamente e revalidadas.
4. Os casos negativos MCP acima são candidatos a testes automatizados de regressão em uma futura tarefa de manutenção do código. As verificações manuais bem-sucedidas, por si só, não justificam alterar a implementação.

Nenhum código-fonte, documentação existente, teste ou configuração de CI foi alterado durante o experimento de instalação limpa.
