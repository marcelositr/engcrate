# ADR 0010: tipos, identificação por conteúdo e limites de anexos

- Estado: Aprovada
- Data: 2026-12-25
- Responsável pela decisão: Marcelo
- Decisão relacionada: decisão de produto 18, aprovada em 2026-12-23

## Contexto

O Engcrate armazena conhecimento de projetos pertencente ao usuário em Markdown e anexos locais. O beta da Fase 5 valida caminhos, nomes e limites de symlinks dos anexos, mas não aplica allowlist de tipos de mídia, limite por arquivo nem aviso de crescimento agregado. A importação e exportação da versão 1.0 exigem uma política precisa e portável. Extensões e metadados MIME fornecidos pelo usuário não são evidência confiável do conteúdo real.

## Decisão

### Conteúdo permitido

Os únicos formatos permitidos como anexos são:

- Imagem JPEG
- Imagem PNG
- Imagem GIF
- Imagem WebP
- Documento PDF
- Texto puro

SVG está explicitamente excluído. Formatos executáveis estão excluídos. Nenhum outro formato é permitido implicitamente.

### Identificação pelo conteúdo

1. Determinar o formato real a partir dos bytes do arquivo, usando inspeção/assinaturas específicas de cada formato. A extensão do nome e qualquer tipo MIME fornecido pelo usuário são apenas pistas; nenhum deles pode autorizar um anexo.
2. Uma divergência entre o conteúdo detectado e a extensão do nome deve ser relatada. O importador/validador não pode aceitar silenciosamente um conteúdo proibido só porque sua extensão é permitida.
3. Texto puro deve ser texto UTF-8 válido e não pode conter bytes NUL. Ele é armazenado e exportado como dado inerte.
4. Rejeitar conteúdo reconhecido como formato executável, mesmo que o nome do arquivo use uma extensão permitida.
5. O Engcrate nunca executa anexos e não os renderiza nem abre automaticamente em prévia. Isso não é uma garantia de sandbox para aplicativos externos que o usuário abrir.

### Limites de tamanho e aviso de crescimento

1. O tamanho máximo de um anexo é 10 MiB (10 × 1024 × 1024 bytes). Um anexo maior que esse limite é excluído/rejeitado e relatado; nunca deve ser truncado silenciosamente.
2. Calcular o tamanho agregado dos anexos a partir dos arquivos regulares realmente armazenados na árvore dedicada `attachments/` da instância, sem seguir symlinks.
3. Quando o tamanho agregado ultrapassar 100 MiB (100 × 1024 × 1024 bytes), emitir um aviso claro que informe o total medido e explique o crescimento do repositório. É somente um aviso: não pode bloquear importação, captura, exportação nem outras operações que seriam válidas.
4. O aviso agregado considera os bytes dos anexos armazenados, não o histórico Git nem o tamanho compactado do repositório.

### Segurança de caminhos e links

A contenção de caminhos da instância continua obrigatória. Caminhos de anexos devem permanecer sob o diretório `attachments/` da instância ativa; rejeitar traversal e symlinks que escapem da instância. Links Markdown relativos são canônicos. A validação deve identificar o arquivo de origem e a linha quando um destino de link for inválido ou estiver ausente, sempre que essa informação estiver disponível.

### Comportamento de importação e exportação

- A importação classifica cada candidato pelo conteúdo, não pela extensão.
- Anexos permitidos dentro do limite por arquivo podem ser copiados para a árvore dedicada de anexos.
- Candidatos proibidos, malformados, grandes demais ou ilegíveis são excluídos e listados no relatório de importação com o motivo.
- Um aviso de tamanho agregado deve constar no relatório quando o total projetado ou resultante ultrapassar 100 MiB. O aviso não altera a decisão de importar.
- A exportação copia byte a byte todos os arquivos regulares já armazenados em `attachments/`. Ela não reaplica a allowlist de importação nem o limite de 10 MiB por arquivo da importação, e não descarta formatos desconhecidos ou legados. Isso preserva dados pertencentes ao usuário que já existiam na instância, inclusive arquivos criados antes desta política. O limite agregado de 100 MiB continua sendo apenas um aviso; a exportação informa o total armazenado medido e nunca bloqueia somente porque esse limite foi ultrapassado.
- A exportação preserva links relativos portáveis e não modifica a instância de origem.

## Justificativa

A identificação pelo conteúdo impede que um executável renomeado ou arquivo proibido passe por uma verificação superficial de extensão. Excluir SVG evita aceitar um formato com conteúdo ativo quando o contrato de anexos do produto é limitado a imagens raster comuns, PDF e texto inerte. O limite por arquivo restringe entradas individuais, enquanto o aviso agregado informa o usuário sobre o crescimento do repositório Git sem impor uma proibição arbitrária ao armazenamento total.

Os limites usam unidades binárias MiB para que o comportamento seja exato e consistente entre plataformas.

## Consequências

- A allowlist e os limites são política estável do produto, não configurações padrão ajustáveis pelo usuário na versão 1.0.
- A implementação deve usar APIs portáveis de Rust e não pode depender de semântica exclusiva de Unix.
- O importador e o validador precisam de testes hostis para formatos disfarçados, assinaturas executáveis, texto malformado, divergência extensão/conteúdo, escape por symlink, limites exatos de tamanho e comportamento do aviso agregado.
- Esta ADR não autoriza execução de anexos, prévia/renderização, acesso à rede, commits ou pushes automáticos, nem alterações ao limite MCP somente leitura.

## Aprovação

Aprovada por Marcelo em 2026-12-25. A implementação está autorizada somente dentro desta política e do escopo aprovado da Fase 6.
