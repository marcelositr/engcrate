# ADR 0009: recuperação explícita de registro de instâncias corrompido

- Estado: Aprovada
- Data: 2026-12-25
- Responsável pela decisão: Marcelo

## Contexto

O registro é um metadado local da máquina usado para descobrir e selecionar instâncias do Engcrate. Quando seu JSON ou schema é inválido, o `doctor` consegue diagnosticar o problema, mas o comando atual `instance register` também carrega o registro e, portanto, não consegue recuperar essa corrupção. Recomendar que o usuário registre a instância novamente não oferece, nesse cenário, um caminho de recuperação executável.

O registro não é a fonte da verdade do conteúdo das instâncias. Cada instância possui seu próprio marcador e seus dados em Markdown. Porém, um registro corrompido pode conter os únicos caminhos e rótulos conhecidos de várias instâncias.

## Decisão

1. Adicionar um comando explícito: `engcrate instance recover <CAMINHO> [--label RÓTULO]`.
2. A recuperação só é permitida quando existe um arquivo de registro cujos bytes podem ser lidos, mas a decodificação UTF-8, interpretação JSON, validação do schema ou validação semântica falha. Se o sistema de arquivos não permite ler o arquivo, a recuperação deve falhar sem alterá-lo; o usuário precisa restaurar o acesso de leitura e tentar novamente. Se o registro não existe, o procedimento correto continua sendo o registro normal. Se o registro é válido, a recuperação deve recusar a operação e orientar o usuário a usar `instance register`.
3. Antes de alterar o estado do registro, canonicalizar o caminho informado e validar integralmente o marcador existente da instância, incluindo a versão de formato suportada e o UUID. Instância inválida, ausente ou inacessível deve causar falha sem modificar o registro.
4. Preservar o registro corrompido byte a byte em um backup com nome único, ao lado do arquivo original. A criação do backup deve ser exclusiva e nunca sobrescrever um arquivo existente. O backup deve ser gravado integralmente e sincronizado antes da substituição do registro.
5. Depois de preservar o backup com segurança, substituir atomicamente o registro por um registro de versão 1 válido segundo o schema, contendo a instância informada como única entrada e selecionando-a como instância ativa. O rótulo opcional é aplicado somente a essa entrada.
6. Não tentar inferir nem procurar outras instâncias automaticamente. O registro corrompido pode conter entradas adicionais que não podem ser reconstruídas com segurança. O comando deve informar que essas instâncias precisam ser registradas novamente, uma a uma, com `instance register`.
7. Em caso de sucesso, informar o caminho exato do backup e o UUID da instância recuperada. Em caso de falha, apresentar um erro acionável e nunca descartar o backup silenciosamente.
8. A recuperação não pode modificar marcadores de instância, conteúdo Markdown, anexos, repositórios Git nem qualquer dado dentro da instância informada.
9. Adicionar testes para caminhos e marcadores inválidos, JSON malformado, registros inválidos segundo o schema, preservação exata do backup, colisão de nomes de backup, seleção bem-sucedida da instância ativa, novo registro de instâncias adicionais e segurança em cenários de falha.

## Consequências

- O usuário poderá se recuperar de um registro corrompido sem editar manualmente um arquivo de configuração do sistema.
- A recuperação é intencionalmente explícita e conservadora: restaura uma instância validada, não um conjunto desconhecido de registros.
- Os bytes originais corrompidos continuam disponíveis para inspeção ou recuperação manual.
- As outras instâncias não são apagadas, mas deixam de estar registradas até que o usuário as registre novamente.
- O comando é uma operação local no registro; não introduz acesso à rede, operações automáticas de Git nem alterações ao contrato MCP somente leitura.

## Aprovação

Aprovada pelo responsável pela decisão em 2026-12-25. A implementação está autorizada dentro do escopo e das garantias definidos acima.
