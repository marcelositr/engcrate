PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin
MANDIR ?= $(PREFIX)/share/man
DESTDIR ?=
CARGO ?= cargo
INSTALL ?= install

MAN1_PAGES = \
	man/man1/engcrate.1 \
	man/man1/engcrate-import.1 \
	man/man1/engcrate-export.1 \
	man/man1/engcrate-instance.1 \
	man/man1/engcrate-search.1 \
	man/man1/engcrate-mcp.1

MAN1_PT_BR_PAGES = \
	man/pt_BR/man1/engcrate.1 \
	man/pt_BR/man1/engcrate-import.1 \
	man/pt_BR/man1/engcrate-export.1 \
	man/pt_BR/man1/engcrate-instance.1 \
	man/pt_BR/man1/engcrate-search.1 \
	man/pt_BR/man1/engcrate-mcp.1

.PHONY: build install uninstall check-man

build:
	$(CARGO) build --release --locked

install:
	test -x target/release/engcrate || { echo "run make build first"; exit 1; }
	$(INSTALL) -D -m 0755 target/release/engcrate "$(DESTDIR)$(BINDIR)/engcrate"
	for page in $(MAN1_PAGES); do \
		$(INSTALL) -D -m 0644 "$$page" "$(DESTDIR)$(MANDIR)/man1/$$(basename "$$page")" || exit $$?; \
	done
	for page in $(MAN1_PT_BR_PAGES); do \
		$(INSTALL) -D -m 0644 "$$page" "$(DESTDIR)$(MANDIR)/pt_BR/man1/$$(basename "$$page")" || exit $$?; \
	done

uninstall:
	rm -f "$(DESTDIR)$(BINDIR)/engcrate"
	for page in $(MAN1_PAGES); do \
		rm -f "$(DESTDIR)$(MANDIR)/man1/$$(basename "$$page")"; \
	done
	for page in $(MAN1_PT_BR_PAGES); do \
		rm -f "$(DESTDIR)$(MANDIR)/pt_BR/man1/$$(basename "$$page")"; \
	done

check-man:
	@if command -v mandoc >/dev/null 2>&1; then \
		for page in $(MAN1_PAGES) $(MAN1_PT_BR_PAGES); do mandoc -Tlint "$$page" || exit $$?; done; \
	elif command -v groff >/dev/null 2>&1; then \
		for page in $(MAN1_PAGES) $(MAN1_PT_BR_PAGES); do groff -man -Tutf8 -z "$$page" || exit $$?; done; \
	else \
		echo "check-man requires mandoc or groff"; exit 1; \
	fi
