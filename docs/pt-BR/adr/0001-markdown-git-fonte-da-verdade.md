# ADR 0001: Markdown e Git são a fonte da verdade

Estado: Aceita. Data: 23/12/2026.

Contexto: o conteúdo precisa continuar portável e inspecionável sem runtime proprietário; a sincronização deve ficar sob controle do usuário.

Decisão: o conteúdo canônico é Markdown em um repositório Git. SQLite é somente derivado. Commits e pushes Git são ações manuais do usuário.

Consequências: os arquivos permanecem legíveis e portáveis. A CLI não pode presumir que Git esteja instalado para leitura/exportação. Não há commits nem pushes automáticos.
