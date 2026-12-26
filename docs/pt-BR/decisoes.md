# Engcrate — 24 decisões aprovadas

- **Estado:** Normativo e aprovado
- **Responsável pelas decisões:** Marcelo
- **Data de aprovação:** 2026-12-23
- **Idioma canônico:** inglês para identificadores do produto, comandos, diretórios e código; este documento também é mantido em português brasileiro.

Este documento é o registro permanente no repositório das 24 decisões de produto aprovadas por Marcelo em 2026-12-23. Ele integra o contrato do Engcrate 1.0 e substitui resumos informais e contexto de conversas. As ADRs históricas continuam válidas, exceto quando uma ADR posterior aprovada as altera explicitamente. Em particular, a ADR 0008 controla a sequência de validação das plataformas.

## As 24 decisões

1. **Nome do produto.** O produto e o comando se chamam `engcrate`. As alternativas `brainbox`, `knowbox` e `engbox` foram descartadas por colisões de nome. Fazer uma conferência final de disponibilidade antes de qualquer publicação pública.
2. **Idioma canônico.** Inglês é o idioma canônico para identificadores do produto, comandos, nomes de diretórios e código-fonte. A documentação completa também deve estar disponível em português brasileiro.
3. **Licença e propriedade.** O software usa licença MIT. O conteúdo das notas pertence ao usuário.
4. **Implementação.** Rust e um único binário são as escolhas de implementação. Os custos aceitos são uma curva de aprendizado maior e compilação mais lenta.
5. **Plataformas.** O escopo pretendido inclui Linux, macOS e Windows. A ADR 0008 altera a sequência de validação: a prova multiplataforma só acontece depois do uso real e da decisão posterior de abrir o repositório. O código deve ser portável desde o início. A documentação não pode prometer suporte a plataformas antes de sua validação e aprovação.
6. **MCP.** O MCP é somente leitura na versão 1.0. Recursos de escrita poderão ser considerados depois, somente como operações opt-in com diff revisável.
7. **Busca.** A versão 1.0 oferece busca textual forte. SQLite FTS5 é um índice derivado, descartável e reconstruível. Embeddings ficam para depois.
8. **Foco do produto.** Engcrate tem foco em engenharia e projetos. Estado, decisão, runbook e postmortem são registros de conhecimento de primeira classe.
9. **Distribuição.** Quando o repositório for aberto, os canais previstos são GitHub Releases com checksums e `cargo install`. Homebrew e winget ficam para depois de o beta comprovar uso real.
10. **Contribuições e suporte.** Contribuições são bem-vindas. O suporte não possui garantia nem compromisso de nível de serviço.
11. **Obsidian.** Obsidian é um visualizador opcional. Links Markdown relativos e portáveis são canônicos. Engcrate não terá editor próprio, e wikilinks não são o formato canônico de links.
12. **Sincronização.** Git é o único mecanismo de sincronização fornecido pelo Engcrate. O uso de Obsidian Sync, se houver, é responsabilidade do usuário e não tem promessa do Engcrate.
13. **Neutralidade de IA.** Engcrate permanece neutro em relação a provedores e clientes de IA. Qualquer CLI pode consumir contexto por MCP e `AGENTS.md`. Não existe IA embutida, gerenciamento de chaves de API nem runtime de IA local.
14. **Privacidade.** Telemetria zero. Dados e fluxos do produto permanecem locais.
15. **Modelo de negócio.** Engcrate é gratuito e open source. Não existe plano pago.
16. **Importação.** A importação aceita diretórios Markdown genéricos e vaults do Obsidian. Deve produzir um relatório que identifique o que foi importado, convertido e excluído.
17. **Modelo de uso.** A versão 1.0 é voltada ao uso individual. O compartilhamento é feito pelo próprio usuário via Git.
18. **Anexos.** Anexos são locais e ficam em diretório próprio. A allowlist normativa, identificação pelo conteúdo, limite por arquivo e aviso de crescimento agregado estão definidos na [ADR 0010](adr/0010-politica-de-anexos.md): JPEG, PNG, GIF, WebP, PDF e texto puro; sem formatos executáveis ou SVG; máximo de 10 MiB por anexo; avisar quando o total de anexos ultrapassar 100 MiB, sem bloquear.
19. **Sem gerenciador de tarefas.** Engcrate não é um gerenciador de tarefas. O próximo passo de um projeto fica em `state.md`.
20. **Operações Git manuais.** Commits Git são manuais. Engcrate pode avisar que existem alterações pendentes e sugerir uma mensagem de commit, mas nunca pode fazer commit ou push automaticamente.
21. **Várias instâncias.** Várias instâncias são permitidas, com exatamente uma instância ativa por execução.
22. **Importação Obsidian e higiene Git.** Wikilinks resolvíveis são convertidos durante a importação e os resultados da conversão são relatados. O diretório `.obsidian/` é ignorado pelo Git.
23. **Busca sem acentos.** A busca ignora diacríticos e oferece suporte a português e inglês.
24. **Validação.** Avisos de validação identificam arquivo, linha e correção sugerida. O modo estrito é opcional.

## Precedência e controle de mudanças

Estas 24 decisões são restrições vinculantes do produto. Uma mudança de implementação ou documentação que entre em conflito com qualquer uma delas exige uma ADR explícita e aprovada antes de ser realizada. A ADR 0008 continua sendo o registro autoritativo da sequência beta privado Linux primeiro e da prova multiplataforma adiada. A política de anexos é detalhada adicionalmente pela ADR 0010.

Uma publicação pública futura exige uma conferência final de disponibilidade do nome do produto e dos identificadores de distribuição. Este documento não autoriza abrir o repositório, publicar pacotes, criar releases públicos ou prometer suporte a plataformas.

## Registros relacionados

- [Índice de ADRs e decisões arquiteturais](adr/)
- [ADR 0008: beta privado Linux e prova multiplataforma adiada](../en/adr/0008-linux-first-private-beta.md)
- [ADR 0010: política de anexos](adr/0010-politica-de-anexos.md)
- [ADR 0011: atualização de dependências para a candidata 1.0](adr/0011-atualizacao-dependencias-1.0.md)
- [Especificação do produto](especificacao.md)
