# Páginas de manual Unix

O Engcrate fornece páginas de manual da seção 1 em inglês em man/man1 e traduções em português brasileiro em man/pt_BR/man1. Elas usam o formato tradicional man/troff e não adicionam dependência Rust em tempo de execução. As páginas em português são instaladas no diretório de locale pt_BR para que man possa selecioná-las quando o locale do sistema estiver configurado.

## Compilar e instalar

Na raiz do checkout:

    make check-man
    make build
    sudo make install

O prefixo padrão é /usr/local. O executável é instalado em /usr/local/bin e as páginas em /usr/local/share/man/man1. Para empacotamento e instalação em diretório temporário, é possível sobrescrever PREFIX, BINDIR, MANDIR ou DESTDIR.

Para preparar a árvore de um pacote:

    make install DESTDIR=/tmp/package-root PREFIX=/usr

Para remover os arquivos instalados por este Makefile:

    sudo make uninstall

O cargo install instala somente o executável. O Cargo não instala páginas de manual do sistema. Use o Makefile quando quiser instalar o binário e as páginas juntos.

## Manutenção

O contrato de comandos em docs/pt-BR/comandos.md e a implementação em src/main.rs são as referências para a sintaxe. Mantenha a documentação em inglês e português alinhada. Cada comando, opção, variável de ambiente, caminho e código de saída documentado precisa corresponder ao comportamento implementado.

Execute make check-man depois de editar uma página. O alvo prefere mandoc -Tlint; se não estiver instalado, usa groff -man -Tutf8 -z. As páginas são instaladas sem compressão como arquivos .1. O banco de páginas do sistema pode indexá-las com mandb.
