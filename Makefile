# ARA 238 — Jornalismo Comunitário
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara238 demo

serve: build
	./bin/ara238 serve

grafico: build
	./bin/ara238 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara238 grafico /tmp/grafico-238.svg
	diff assets/grafico.svg /tmp/grafico-238.svg
	./bin/ara238 demo > /dev/null
	./bin/ara238 checar exemplo/pauta-exemplo.json > /dev/null

clean:
	cargo clean
