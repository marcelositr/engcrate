# Relatório da Fase 3: busca profissional com FTS5

Status: APROVADA PELO MUÇARELO E PELO RESPONSÁVEL; Fase 3 integrada à `main` pelo PR #5 em 23/12/2026, merge commit `3d15fb310316a5c80653df12830c8ea4879e98cc`. Commit de implementação auditado: `5854672`.

Este relatório é um registro histórico da implementação da Fase 3 e da linha de base de dependências do beta 0.2. Os pins exatos `rusqlite 0.40.2` / `libsqlite3-sys 0.38.2` registrados abaixo foram substituídos para a candidata 1.0 pela [ADR 0011](adr/0011-atualizacao-dependencias-1.0.md); os resultados da Fase 3 continuam válidos para o código e lockfile testados naquele momento.

## Escopo entregue

- Índice SQLite FTS5 descartável em `.engcrate/index.sqlite`; Markdown continua sendo a única fonte da verdade.
- Criação e recuperação automática quando o índice regular está ausente, corrompido ou incompatível; caminhos com symlink ou objeto que não seja arquivo regular são recusados.
- Indexação incremental durante a busca, incluindo Markdown editado externamente; arquivos apagados ou que se tornaram inválidos saem do índice.
- Comando `search` com saída humana e JSON estável, filtros por projeto/tipo, limites documentados, tratamento literal de tokens, busca sem distinção de caixa/acentos e pesos BM25 por campo.
- Comando `index rebuild` para regeneração completa explícita sem modificar Markdown.
- Corpus fictício versionado e testes para consultas vazias/hostis, recuperação do índice, edição manual e confinamento.
- Documentação dos comandos em inglês e português brasileiro e este relatório.

## Últimos resultados Linux registrados

Somente o resultado mais recente do benchmark Release está registrado aqui. As execuções Debug e Release anteriores foram intencionalmente omitidas.

| Medição | Último resultado |
|---|---:|
| Recall@10 do corpus fictício | 18/18 = 1,000 |
| Geração do corpus sintético (10.000 notas Markdown) | 199,40 ms |
| Reconstrução inicial do índice (10.000 notas) | 1,50 s |
| Busca p50 ponta a ponta (9 invocações reais da CLI) | 202,94 ms |
| Busca p95 ponta a ponta (9 invocações reais da CLI) | 218,33 ms |
| Build Release limpo | 582,784 s |
| Tamanho do executável Release | 13 MB (listagem do sistema de arquivos) |
| Seções text + data + bss do executável | 10.178.541 bytes |

O benchmark inicia nove processos reais da CLI e inclui inicialização do processo, resolução da instância, verificação de compatibilidade do índice, varredura incremental do sistema de arquivos e consulta FTS5. Com apenas nove amostras, p95 é uma estimativa de amostra pequena, não uma garantia estatística de latência. Os tempos são específicos deste ambiente Linux virtualizado e não representam uma medição multiplataforma.

## Evidências de build e testes

No código final formatado em `5854672`, Marcelo informou:

- `cargo fmt --all -- --check`: passou.
- `cargo build --release`: passou.
- `cargo test --all-targets -- --nocapture`: passou:
  - 24 testes unitários da biblioteca;
  - 14 testes E2E da CLI;
  - 4 testes golden;
  - 2 testes E2E de busca;
  - 1 teste de confinamento de escrita;
  - avaliação de recall: 18/18 resultados esperados.
- Um benchmark manual de 10 mil notas permanece marcado como ignorado na suíte normal; foi executado separadamente para produzir as medições mais recentes acima.
- `git diff --check`: passou.
- A branch `phase-3-search` foi enviada ao remoto em `5854672`; a árvore de trabalho foi informada como limpa e as branches local/remota alinhadas.

Esses resultados são os testes locais reportados por Marcelo, não uma execução de CI. O GitHub Actions continua pausado/manual por decisão explícita; nenhum workflow foi acionado nesta fase.

## Ambiente de medição e custo da dependência

- Chromebook com ChromeOS e container Debian GNU/Linux 13.8 (Chrostini/KVM), arquitetura x86_64.
- Intel Celeron N4020, com 2 CPUs visíveis no container.
- Rust/Cargo 1.100.1.
- `rusqlite 0.40.2`, resolvendo para `libsqlite3-sys 0.38.2`, com SQLite/FTS5 incorporada.
- Build Release limpo após `cargo clean`: 582,784 segundos reais; 975,971 segundos de CPU user; 51,006 segundos de CPU system.
- Binário Release: 13 MB conforme a listagem do sistema de arquivos; `size` informou text 9.807.253, data 368.584 e bss 2.704 bytes (total 10.178.541).

O tamanho é do executável Engcrate completo. Como não foi fornecido tamanho de referência da Fase 2, não afirmamos o aumento incremental causado pelo SQLite. O tempo de build limpo é uma medição única neste ambiente, não uma comparação controlada.

A escolha da dependência está registrada na ADR 0007: versão exata `rusqlite 0.40.2`, crates com licença compatível com MIT e SQLite em domínio público, com compilação incorporada para garantir FTS5 sem depender das opções da SQLite do sistema. A versão exata foi compilada no Linux. A prova em Windows/macOS dessa dependência está adiada conforme a ADR 0008, até depois de o responsável aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório; não é um gate do beta privado Linux atual.

## Limitações e riscos conhecidos

- O tokenizer FTS5 `unicode61 remove_diacritics 2` trata caixa e diacríticos comuns, mas não implementa stemming nem morfologia específica de idioma.
- Na implementação da Fase 3, a atualização incremental usava timestamp de modificação e tamanho em bytes. Uma edição externa que preservasse exatamente ambos poderia escapar do detector leve daquela versão; `index rebuild` forçava a varredura completa.
- Nove amostras não sustentam conclusões fortes sobre latência de cauda.
- A evidência atual é somente Linux. A execução multiplataforma anterior do spike da Fase 0 não comprova a versão de produção `rusqlite 0.40.2` em Windows/macOS.
- A CI continua pausada. Nenhum resultado de CI é alegado.

## Situação dos critérios de aceite

A implementação e os testes Linux reportados atendem aos critérios funcionais da fase, incluindo recall@10 >= 0,90 (medido em 1,000). O benchmark com 10 mil notas e as medições de dependência/build estão documentados com suas limitações.

**A Fase 3 foi auditada independentemente e aprovada pelo Muçarelo, depois integrada pelo PR #5.** A Fase 4 prosseguiu como etapa separada e foi aprovada e integrada posteriormente pelo PR #6. O GitHub Actions permaneceu pausado; nenhum dos merges exigiu execução de CI.

## Decisão de plataformas vigente (2026-12-24)

Este relatório histórico registra o cronograma de plataformas válido quando a fase foi concluída. A ADR 0008 substitui aquele cronograma: o beta privado atual é somente Linux. Windows e macOS continuam como alvos internos de longo prazo, e os requisitos de portabilidade permanecem obrigatórios, mas não existe promessa de suporte atual ou iminente aos usuários. A prova multiplataforma e os binários ficam adiados até o Marcelo aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. A matriz completa exige autorização explícita do dono.

## Correção posterior da atualização da busca (2026-12-25)

A limitação acima descreve a implementação auditada na Fase 3. Uma correção posterior alterou a varredura incremental: cada arquivo candidato Markdown gerenciado e legível é lido e recebe uma impressão digital em toda busca. Os metadados em cache são reaproveitados somente quando timestamp de modificação, tamanho em bytes e impressão digital do conteúdo coincidem. Portanto, uma edição externa que preserve timestamp e tamanho continua sendo detectada. `index rebuild` permanece disponível para reconstrução completa explícita, mas não é necessário nesse caso. A contrapartida é que arquivos inalterados ainda são lidos para verificar seu conteúdo, embora não sejam reanalisados nem gravados desnecessariamente no índice.

