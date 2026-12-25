# Fluxo Git de uma instância Engcrate

Uma instância Engcrate é um diretório normal, destinado a ficar em seu próprio repositório Git privado, separado do repositório do produto. Git é o único mecanismo de sincronização. O Engcrate nunca faz commit, push, pull nem resolve conflitos automaticamente.

## O que o Git versiona

O marcador da instância em `.engcrate/instance.json` pertence à instância e deve ser versionado. Notas Markdown, arquivos de projetos, modelos e anexos também fazem parte do repositório.

O registro de instâncias da máquina fica fora da instância e não é sincronizado. O índice de busca derivado e os diretórios temporários/de cache são ignorados pelo `.gitignore` do template, incluindo `.engcrate/index.sqlite`. Markdown e histórico Git continuam sendo a fonte da verdade.

Mantenha o remoto privado quando a instância contiver conhecimento privado de projetos. Antes de cada commit, revise os arquivos staged em busca de credenciais, tokens, chaves privadas e dados pessoais não relacionados.

## Iniciar uma sessão de trabalho

Execute estes comandos na raiz da instância:

```sh
git status --short
git pull --ff-only origin main
```

O pull pressupõe uma árvore de trabalho limpa e uma branch que possa avançar por fast-forward. Se `git status --short` mostrar alterações locais, inspecione-as primeiro. Faça commit do trabalho que deseja preservar ou guarde-o deliberadamente antes de sincronizar; não descarte alterações apenas para fazer o pull funcionar.

Se o repositório usar outra branch padrão, substitua `main` pelo nome correto.

## Salvar e publicar alterações

Revise as mudanças, adicione somente os arquivos que deseja publicar, inspecione o diff staged e então faça commit e push:

```sh
git status --short
git diff
git add <CAMINHOS>
git diff --cached --check
git diff --cached
git commit -m "Descreva a atualização do conhecimento"
git push origin main
```

Quando possível, use caminhos explícitos no `git add`. Não presuma que todo arquivo não rastreado deve entrar no repositório. O diff staged é a revisão final antes do commit.

O commit passa a fazer parte do histórico local. O push envia esses commits ao remoto configurado. As duas ações são sempre iniciadas pelo usuário.

## Trabalhar em mais de uma máquina

No início de cada sessão, faça pull antes de editar. Depois de criar commits, faça push.

Se o push for recusado porque o remoto possui commits ausentes na branch local, confirme primeiro que a árvore de trabalho está limpa. Depois busque as alterações e reaplique seus commits sobre a branch remota:

```sh
git status --short
git fetch origin
git rebase origin/main
```

Se o Git informar conflito:

1. Execute `git status` para identificar os arquivos em conflito.
2. Abra cada arquivo e resolva os trechos `<<<<<<<`, `=======` e `>>>>>>>`, preservando o conteúdo correto.
3. Adicione cada arquivo resolvido com `git add <CAMINHO>`.
4. Continue com `git rebase --continue`.
5. Repita até o rebase terminar; depois revise o histórico e o estado da árvore antes do push.

Se não quiser continuar o rebase, `git rebase --abort` retorna a branch ao estado anterior. Não use force push para sobrescrever o histórico remoto. Se o conflito não estiver claro, pare e preserve as duas versões antes de alterar qualquer conteúdo.

## Clonar ou mover uma instância

O clone contém o marcador versionado da instância, mas não contém o registro local da máquina. Registre o clone na máquina nova:

```sh
git clone <URL_DO_REPOSITORIO_PRIVADO> <CAMINHO_DA_INSTANCIA>
engcrate instance register <CAMINHO_DA_INSTANCIA>
engcrate instance list
```

O registro confere o marcador e cria ou atualiza a entrada local. Ele não seleciona a instância como padrão. Para selecioná-la, use o UUID exibido por `instance list`:

```sh
engcrate instance use <UUID_DA_INSTANCIA>
```

Como alternativa, selecione o caminho para um único comando com `engcrate --instance <CAMINHO_DA_INSTANCIA> <COMANDO>`.

Ao mover uma instância existente para outro caminho na mesma máquina, execute `engcrate instance register <NOVO_CAMINHO>`. O UUID do marcador permite ao Engcrate atualizar o caminho no registro local. O próprio registro nunca é copiado pelo Git.

## Restaurar um arquivo do histórico Git

Inspecione o histórico do arquivo e a versão que deseja recuperar:

```sh
git log --oneline -- <CAMINHO>
git show <COMMIT>:<CAMINHO>
```

Para restaurar essa versão na árvore de trabalho:

```sh
git restore --source=<COMMIT> -- <CAMINHO>
git diff -- <CAMINHO>
```

Revise o resultado; se estiver correto, adicione e faça commit da restauração. Isso recupera somente o caminho selecionado, não reverte a instância inteira. Evite usar `git reset --hard`, `git clean -fd` e force push como métodos rotineiros de recuperação, pois podem destruir trabalho não relacionado.

## Checklist de segurança

- Mantenha o repositório da instância separado do checkout do produto Engcrate.
- Use um remoto privado para conhecimento privado.
- Faça pull antes de começar a trabalhar em outra máquina.
- Revise `git status` e o diff staged antes do commit.
- Resolva conflitos deliberadamente; não sobrescreva o histórico remoto.
- Lembre-se de que o registro local é específico da máquina e o índice de busca pode ser reconstruído.
- O Engcrate não executa operações Git em seu nome.
