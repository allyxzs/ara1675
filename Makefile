.PHONY: build test demo grafico serve assets check clean
build:
	./bin/ara1675 --version
test:
	cargo test
demo:
	./bin/ara1675 demo
grafico:
	./bin/ara1675 grafico assets/grafico.svg
serve:
	./bin/ara1675 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1675 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara1675 demo > /dev/null
	./bin/ara1675 analyze exemplo/items.json > /dev/null
clean:
	cargo clean
