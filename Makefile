.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1607 demo
serve: build
	./bin/ara1607 serve
grafico: build
	./bin/ara1607 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1607 grafico /tmp/ara1607-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1607-grafico-check.svg
	./bin/ara1607 demo > /dev/null
	./bin/ara1607 analyze exemplo/entrada.json > /dev/null
clean:
	cargo clean
