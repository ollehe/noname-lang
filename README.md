# noname-lang
Learning how to build a compiler for a toy-but-not-so-toy-language

## Development workflow

- For every issue open a branch titled `issue-<issue-number>`.
- For each new method add at least one unit-test (according to the rust philosophy)
- When all tests are passing open a PR and link the issue using the  `Closes #<issue-number>`
- Code formatted using rust-fmt

## Testing grammar
We validate the grammar using antlr in two ways.
1. We ensure that our grammar outputs a valid tree for the example file(s) (there will be more)
2. We generate random programms using `grammarinator`.

To generate random programs we use a python virtual environment (.venv).

Create venv. Assume you sit at root directory.
```sh
python3 -m venv .venv
source .venv/bin/activate
pip install grammarinator
```
Process ANTLR grammar
```sh
grammarinator-process docs/NoName.g4 \
  --no-actions \
  --rule program \
  -o fuzz/.gen
```
Generate valid programs (here: 100 tests of recursion depth 40)
```sh
mkdir -p fuzz/generated
grammarinator-generate NoNameGenerator.NoNameGenerator \
  --sys-path fuzz/.gen \
  --rule program \
  --max-depth 40 \
  -n 100 \
  --out fuzz/generated/test_%d.nn
```
When you are done deactivate the virtual environment by
```sh
deactivate
```
