V2 = dist/v2
V3 = dist/v3
ARTIFACTS = ../download
ARTIFACTS_V2 = $(ARTIFACTS)/v2
ARTIFACTS_V3 = $(ARTIFACTS)/v3
NAME = claude-companion
UNAME_S := $(shell uname -s)
ifeq ($(UNAME_S),Linux)
  CHROME := google-chrome
else
  CHROME := "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
endif

.PHONY: build package zip xpi crx lint lint-check typecheck test test-coverage format format-check web-ext-lint clean

# Webpack emits both variants directly into dist/v2 + dist/v3.
build: typecheck
	pnpm exec rimraf $(V2) $(V3)
	pnpm exec webpack --config webpack.config.ts

# Package both variants as .zip, .xpi and .crx into ../download/v{2,3}/.
package: build zip xpi crx
	cp ../README.md $(ARTIFACTS)/README.md

zip:
	mkdir -p $(ARTIFACTS_V2) $(ARTIFACTS_V3)
	rm -f $(ARTIFACTS_V2)/$(NAME).zip $(ARTIFACTS_V3)/$(NAME).zip
	cd $(V2) && zip -r $(CURDIR)/$(ARTIFACTS_V2)/$(NAME).zip .
	cd $(V3) && zip -r $(CURDIR)/$(ARTIFACTS_V3)/$(NAME).zip .

xpi:
	mkdir -p $(ARTIFACTS_V2) $(ARTIFACTS_V3)
	pnpm exec web-ext build --source-dir $(V2) --artifacts-dir $(ARTIFACTS_V2) --filename $(NAME).xpi --overwrite-dest
	pnpm exec web-ext build --source-dir $(V3) --artifacts-dir $(ARTIFACTS_V3) --filename $(NAME).xpi --overwrite-dest

crx:
	@if command -v $(CHROME) >/dev/null 2>&1; then \
		mkdir -p $(ARTIFACTS_V2) $(ARTIFACTS_V3); \
		$(CHROME) --pack-extension=$(CURDIR)/$(V2); \
		mv $(V2).crx $(ARTIFACTS_V2)/$(NAME).crx; \
		$(CHROME) --pack-extension=$(CURDIR)/$(V3); \
		mv $(V3).crx $(ARTIFACTS_V3)/$(NAME).crx; \
		rm -f $(V2).pem $(V3).pem; \
	else \
		echo "Warning: Chrome not found at $(CHROME). Skipping CRX packaging."; \
	fi

web-ext-lint:
	pnpm exec web-ext lint --source-dir $(V2)
	pnpm exec web-ext lint --source-dir $(V3)

lint:
	pnpm exec eslint "{src,apps,libs,test}/**/*.ts" --fix

lint-check:
	pnpm exec eslint "{src,apps,libs,test}/**/*.ts"

typecheck:
	pnpm exec tsc --noEmit

test:
	pnpm exec vitest run --coverage

test-coverage:
	pnpm exec vitest run --coverage

format:
	pnpm exec prettier --cache --write .

format-check:
	pnpm exec prettier --cache --check .

clean:
	pnpm exec rimraf dist coverage
