# Unix manual pages

Engcrate ships English section 1 manual pages in man/man1 and Brazilian Portuguese translations in man/pt_BR/man1. They use the traditional man/troff format and add no Rust runtime dependency. The Portuguese pages are installed under the pt_BR locale directory so man can select them when the system locale is configured accordingly.

## Build and install

From a source checkout:

    make check-man
    make build
    sudo make install

The default prefix is /usr/local. The executable is installed to /usr/local/bin and the manual pages to /usr/local/share/man/man1. Override PREFIX, BINDIR, MANDIR or DESTDIR for packaging and staged installs.

For a package build or image staging area:

    make install DESTDIR=/tmp/package-root PREFIX=/usr

To remove the files installed by this Makefile:

    sudo make uninstall

Cargo install installs the executable only; Cargo does not install system manual pages. Use the Makefile when the binary and manuals should be installed together.

## Maintenance

The command contract in docs/en/commands.md and the implementation in src/main.rs are the references for command syntax. Keep the English and Portuguese documentation aligned. Every documented command, option, environment variable, path and exit status must match implemented behavior.

Run make check-man after editing a page. mandoc -Tlint is preferred when installed; otherwise the target uses groff -man -Tutf8 -z. Pages are installed uncompressed as .1 files. The system man database can index them with mandb.
