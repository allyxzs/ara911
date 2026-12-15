# ARA 911 — Aprendizado Contínuo
.PHONY: build test demo simular serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara911 demo

simular: build
	./bin/ara911 simular --passos 1000 --epsilon 0,10 --seed 911 --deriva 500

serve: build
	./bin/ara911 serve

grafico: build
	./bin/ara911 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara911 grafico /tmp/grafico-911.svg
	diff assets/grafico.svg /tmp/grafico-911.svg

clean:
	cargo clean
