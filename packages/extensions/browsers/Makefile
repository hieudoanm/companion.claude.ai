TYPESCRIPT_DIR = typescript
SWIFT_DIR = swift

.PHONY: build package zip xpi crx safari lint lint-check typecheck test test-coverage format format-check web-ext-lint clean

build:
	$(MAKE) -C $(TYPESCRIPT_DIR) build

package:
	$(MAKE) -C $(TYPESCRIPT_DIR) package

zip xpi crx:
	$(MAKE) -C $(TYPESCRIPT_DIR) $@

safari:
	$(MAKE) -C $(SWIFT_DIR) safari

lint:
	$(MAKE) -C $(TYPESCRIPT_DIR) lint

lint-check:
	$(MAKE) -C $(TYPESCRIPT_DIR) lint-check

typecheck:
	$(MAKE) -C $(TYPESCRIPT_DIR) typecheck

test:
	$(MAKE) -C $(TYPESCRIPT_DIR) test

test-coverage:
	$(MAKE) -C $(TYPESCRIPT_DIR) test-coverage

format:
	$(MAKE) -C $(TYPESCRIPT_DIR) format

format-check:
	$(MAKE) -C $(TYPESCRIPT_DIR) format-check

web-ext-lint:
	$(MAKE) -C $(TYPESCRIPT_DIR) web-ext-lint

clean:
	$(MAKE) -C $(TYPESCRIPT_DIR) clean
	$(MAKE) -C $(SWIFT_DIR) clean
	rm -rf download
