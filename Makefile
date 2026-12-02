.PHONY: list next watch all help

list:
	@cargo run -p crucible -- list

next:
	@cargo run -p crucible -- next

watch:
	@cargo run -p crucible -- watch

all:
	@cargo test --workspace --exclude crucible

help:
	@cargo run -p crucible -- help
