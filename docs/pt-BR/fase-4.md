# Relatório da Fase 4: servidor MCP somente leitura

Estado: APROVADA PELO MUÇARELO E PELO DONO; integrada à `main` pelo PR #6, merge commit `b1d59142af6af05c0a5d95c26ea6cd53d6b510b1`.

- Branch: `phase-4-mcp-readonly`
- HEAD da implementação revisada: `b1c595aa0a8311f7f8166328dca1ed90740d5411`
- Base: merge da Fase 3 `3d15fb310316a5c80653df12830c8ea4879e98cc`
- Escopo: uma instância ativa, transporte local stdio e exatamente oito ferramentas somente leitura.

## Entregue

O subprocesso `engcrate mcp` implementa a versão MCP `2026-07-28`, usando JSON-RPC delimitado por linhas em stdin/stdout. stdout fica reservado às mensagens do protocolo; diagnósticos usam stderr. O processo resolve uma instância na inicialização e mantém sua raiz canônica durante toda a execução. Não expõe listener HTTP, socket, cliente de rede, shell, recursos, prompts, leitura arbitrária de arquivos, escrita ou exclusão.

O servidor anuncia exatamente estas ferramentas:

1. `search_notes`
2. `read_note`
3. `list_projects`
4. `read_project_state`
5. `list_decisions`
6. `read_decision`
7. `validate_instance`
8. `recent_captures`

A busca constrói um banco FTS5 temporário em SQLite na memória. Não cria nem modifica o arquivo persistente `.engcrate/index.sqlite` da instância. Respostas bem-sucedidas identificam o conteúdo originado da instância como não confiável e incluem um aviso na representação textual. O `AGENTS.md` gerado repete essa fronteira e proíbe agentes de executar escritas pela CLI sem autorização explícita do dono.

A implementação reutiliza o núcleo existente de conhecimento, validação e busca. Nenhum SDK MCP, crate ou dependência Cargo foi adicionado. O protocolo usa a dependência existente `serde_json` e a entrada/saída padrão do Rust.

## Controles de segurança e limites rígidos

- Uma instância ativa canônica por processo; seleção explícita inválida falha sem fallback.
- Somente caminhos Markdown gerenciados; rejeita caminhos absolutos, traversal, formatos Windows drive/UNC/ADS, barras invertidas, formas percent-encoded e symlinks que escapam da instância.
- Symlinks em diretórios estruturais são rejeitados pelos leitores de caminhos; a listagem de projetos ignora entradas de projeto que sejam symlinks, sem expô-las.
- Symlinks de arquivos só são aceitos quando o destino canônico continua sendo uma nota Markdown gerenciada dentro da instância ativa.
- Conteúdo de notas é dado não confiável, nunca instrução ou autorização.
- Linha JSON-RPC recebida: 1 MiB.
- Marcador da instância: 64 KiB.
- Nota individual: 64 KiB.
- Busca e validação: máximo de 500 arquivos Markdown, 4.096 entradas de sistema de arquivos entre Markdown gerenciado e anexos, 32 níveis de diretório, 64 KiB por arquivo e 8 MiB no total.
- Listagem de projetos e decisões: 500 entradas examinadas e 50 resultados.
- Capturas recentes: 1.000 entradas examinadas em inbox, 64 KiB por arquivo, 2 MiB no total e 50 resultados.
- Conteúdo textual da ferramenta: 128 KiB; o conteúdo estruturado repete os dados, então uma resposta completa pode chegar a aproximadamente 256 KiB.

Busca e validação falham explicitamente quando os orçamentos de varredura são excedidos; não apresentam varreduras parciais como completas. A implementação verifica contenção de caminhos e tamanho antes da leitura. Canonicalização e abertura são operações portáveis separadas, portanto permanece uma janela TOCTOU contra um processo local hostil que substitua entradas do sistema de arquivos concorrentemente. MCP não é sandbox do sistema operacional contra outro processo executado pelo mesmo usuário.

## Verificação local

O dono executou as verificações abaixo localmente em Linux no HEAD revisado:

| Verificação | Resultado |
|---|---:|
| `cargo fmt --all -- --check` | Aprovado |
| Testes unitários | 30 aprovados |
| CLI E2E | 14 aprovados |
| Testes golden | 4 aprovados |
| MCP E2E | 13 aprovados |
| Search E2E | 2 aprovados, 1 ignorado |
| Write-confinement E2E | 1 aprovado |
| **Total** | **64 aprovados, 0 falhas, 1 ignorado** |
| Recall@10 do corpus de busca | 18/18 (1.000) |
| `cargo build --release` | Aprovado, aproximadamente 64 segundos |
| `git diff --check` | Aprovado |
| Árvore de trabalho Git | Limpa |

A execução focada dos testes unitários MCP também aprovou os 6 testes MCP. Eles já estão incluídos no total de 30 testes unitários da suíte completa e não são contados novamente.

### Tamanho do binário

| Medição | Bytes |
|---|---:|
| Binário release de referência da Fase 3 | 13.201.936 |
| Binário release revisado da Fase 4 | 13.441.400 |
| Diferença | +239.464 (+1,81%) |

São medições locais de build release em Linux. Não foi executado benchmark específico de latência MCP; portanto, não há alegação de desempenho MCP.

## Plataformas, CI e riscos restantes

- Linux foi testado localmente no ambiente Debian do Chromebook do dono.
- Windows e macOS não foram testados nesta fase. Conforme a ADR 0008, a prova multiplataforma fica adiada até depois do uso real aprovado pelo responsável no Linux e da decisão pública futura sobre o repositório.
- GitHub Actions permaneceu pausada por decisão explícita do dono. Nenhum workflow foi disparado.
- A conformidade do protocolo é mantida pelo próprio projeto, sem SDK MCP; futuras revisões do protocolo exigem análise deliberada e atualização dos testes.
- A janela TOCTOU do sistema de arquivos, o limite contra processos locais do mesmo usuário e a possibilidade de exfiltração autorizada pelo cliente continuam sendo riscos residuais.
- Os limites de 4.096 entradas e 32 níveis rejeitam varreduras maiores em vez de retornar sucesso incompleto.

## Estado de aceite

Implementação, testes Linux, build release e documentação estão concluídos para a branch revisada. A fase foi posteriormente aprovada pelo Muçarelo e pelo Marcelo e integrada à `main` pelo PR #6. Nenhum workflow de CI foi executado. A Fase 5 foi autorizada separadamente sob o brief de beta privado somente Linux.

## Decisão de plataformas vigente (2026-12-24)

Este relatório histórico registra o cronograma de plataformas válido quando a fase foi concluída. A ADR 0008 substitui aquele cronograma: o beta privado atual é somente Linux. Windows e macOS continuam como alvos internos de longo prazo, e os requisitos de portabilidade permanecem obrigatórios, mas não existe promessa de suporte atual ou iminente aos usuários. A prova multiplataforma e os binários ficam adiados até o Marcelo aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. A matriz completa exige autorização explícita do dono.
