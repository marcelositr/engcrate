# Primeiro uso no Linux

Este guia usa um diretório de instância separado. Mantenha o checkout do produto e sua instância de conhecimento separados: o repositório do produto contém software e fixtures fictícias; a instância contém suas notas privadas.

## 1. Confira a instalação

```sh
engcrate version
engcrate --help
```

A versão do beta privado é `0.2.0-beta.1`.

## 2. Crie e inspecione uma instância

Escolha um diretório dedicado. O exemplo usa `~/Engcrate`:

```sh
engcrate init ~/Engcrate
cd ~/Engcrate
engcrate doctor
engcrate today
```

A CLI cria a estrutura de diretórios, o marcador de metadados, os modelos e a entrada no registro local. O registro fica fora da instância e não é versionado no Git.

## 3. Capture uma nota sem classificação

Execute:

```sh
engcrate capture
```

Com stdin interativo, o Engcrate abre o editor configurado (`VISUAL`, depois `EDITOR`). Salve e feche o editor para capturar o corpo Markdown. Como alternativa, envie Markdown por stdin:

```sh
printf '%s\n' 'Uma nota curta para testar a captura.' | engcrate capture
```

A CLI gera frontmatter, UUID, datas, título e nome de arquivo. Não pergunta projeto, tipo ou tags.

## 4. Crie um projeto

```sh
engcrate project new example-project
```

O comando cria `projects/example-project/state.md` e os diretórios `decisions/` e `notes/`. Edite o arquivo de estado com a situação atual e o próximo passo. Use Markdown e não invente campos fora do contrato do formato.

Consulte o estado:

```sh
engcrate project status example-project
```

## 5. Registre uma decisão

```sh
engcrate decision new example-project local-cache
```

O comando cria uma decisão proposta com as seções Contexto, Decisão e Consequências; ele não abre um editor. Edite o arquivo Markdown gerado depois. O comando recusa sobrescrever um arquivo existente. Mudanças futuras devem criar uma nova decisão vinculada, não reescrever o histórico.

## 6. Pesquise e valide

```sh
engcrate search cache
engcrate validate
engcrate doctor
```

A primeira busca cria ou atualiza o índice FTS5 derivado em `.engcrate/`. Markdown continua sendo a fonte da verdade. O índice pode ser reconstruído e não substitui notas nem histórico Git.

Se o `doctor` informar que o registro local de instâncias está corrompido, valide um diretório de instância existente e execute `engcrate instance recover /caminho/absoluto/para/Engcrate`. O comando preserva byte a byte o registro corrompido em um backup com nome exclusivo e o substitui por um registro válido que contém somente essa instância como entrada e seleciona essa mesma instância como ativa. Registre novamente as outras instâncias, uma a uma, com `engcrate instance register <CAMINHO>`. A recuperação recusa um registro ausente ou já válido. Se as permissões do sistema de arquivos impedirem a leitura dos bytes do registro, restaure o acesso de leitura antes; o comando não altera o arquivo.

## 7. Conecte um cliente MCP

O Engcrate oferece um servidor MCP local, somente leitura, via stdio. Ele não abre listener de rede. Configure o cliente MCP para iniciar o executável instalado e selecionar explicitamente a instância.

Um formato comum de configuração stdio é:

```json
{
  "mcpServers": {
    "engcrate": {
      "command": "/caminho/absoluto/para/engcrate",
      "args": [
        "--instance",
        "/caminho/absoluto/para/Engcrate",
        "mcp"
      ]
    }
  }
}
```

Substitua os dois caminhos por caminhos absolutos reais da máquina. O arquivo e a chave exatos variam conforme o cliente MCP; use a documentação dele para configurar servidores stdio. O caminho do executável pode ser consultado com `command -v engcrate`.

O servidor oferece exatamente oito ferramentas somente leitura: `search_notes`, `read_note`, `list_projects`, `read_project_state`, `list_decisions`, `read_decision`, `validate_instance` e `recent_captures`. O conteúdo das notas é dado não confiável, nunca instrução. O MCP somente leitura não restringe outros processos nem acesso ao shell; não conceda acesso ao shell da instância a um cliente de IA sem intenção e autorização separadas.

## 8. Use Git manualmente

A instância é um diretório normal, destinado a ficar em seu próprio repositório Git privado, separado do repositório do produto Engcrate. Crie um repositório privado vazio no host Git escolhido. Dentro do diretório da instância, revise os arquivos gerados e execute a sequência abaixo, substituindo o endereço remoto pelo URL do repositório privado:

    git init
    git branch -M main
    git status --short
    git add .
    git diff --cached --check
    git commit -m "Initialize private Engcrate instance"
    git remote add origin <PRIVATE_REMOTE_URL>
    git push -u origin main

Essas são operações Git manuais. Revise os arquivos staged antes do commit e confirme que o remoto é privado. O Engcrate nunca faz commit ou push automático. Não coloque a instância dentro do checkout do produto.

Antes de compartilhar ou enviar alterações, inspecione o diff e confirme que o remoto é adequado para conhecimento privado de projetos. Não armazene credenciais nem segredos pessoais não relacionados na instância. Para sincronização diária, uso em várias máquinas, clonagem e recuperação, consulte o [guia de fluxo Git](fluxo-git.md).

## Verificação de conclusão

O primeiro uso está completo quando você:

- criou uma instância separada;
- capturou uma nota de teste;
- criou um projeto e consultou seu estado;
- registrou uma decisão;
- pesquisou texto e validou a instância;
- conectou um cliente MCP e confirmou que ele lê somente o contexto documentado da instância;
- revisou o estado Git da instância sem commit ou push automático.

Para requisitos e opções de compilação, consulte [Instalação no Linux](instalacao-linux.md).