# ARA 967 — Ecossistemas em Dados
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara967 demo

grafico: build
	./bin/ara967 grafico assets/grafico.svg

serve: build
	./bin/ara967 serve

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara967 grafico /tmp/ara967-grafico-check.svg
	diff assets/grafico.svg /tmp/ara967-grafico-check.svg
	./bin/ara967 demo > /dev/null
	./bin/ara967 painel exemplo/indicadores.json > /dev/null

clean:
	cargo clean
