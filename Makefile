.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1591 demo
grafico: build
	./bin/ara1591 grafico assets/grafico.svg
serve: build
	./bin/ara1591 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1591 grafico /tmp/ara1591-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1591-grafico-check.svg
	./bin/ara1591 demo > /dev/null
	./bin/ara1591 plan exemplo/sessao.json > /dev/null
clean:
	cargo clean
