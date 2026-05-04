PREFIX ?= /usr/local
BINDIR = $(PREFIX)/bin
BIN = fafinder
VERBS = scan look hunt dig seek peek

all:
	cargo build --release

install: all
	install -Dm755 target/release/$(BIN) $(DESTDIR)$(BINDIR)/$(BIN)
	for verb in $(VERBS); do \
		ln -sf $(BIN) $(DESTDIR)$(BINDIR)/$$verb; \
	done

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/$(BIN)
	for verb in $(VERBS); do \
		rm -f $(DESTDIR)$(BINDIR)/$$verb; \
	done

clean:
	cargo clean

.PHONY: all install uninstall clean
