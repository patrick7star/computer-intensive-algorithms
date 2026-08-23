debug:
	cargo rustc -q --manifest-path primos/Cargo.toml \
		-- -L./lib -g \
			--extern libc=./lib/liblibc.rlib \
			--extern utilitarios=./lib/libutilitarios.rlib

check-primos:
	RUSTFLAGS="--extern utilitarios=lib/libutilitarios.rlib \
				  --extern libc=lib/liblibc.rlib" \
	cargo check -q --manifest-path primos/Cargo.toml

test-caminho:
	rustc -g --test -o bin/test/ut-caminho ./primos/src/caminho.rs

test-menu:
	RUSTFLAGS="--extern utilitarios=lib/libutilitarios.rlib \
				  --extern libc=lib/liblibc.rlib" \
	cargo test --manifest-path primos/Cargo.toml \
		impressao_do_output_de_args_to_argv \
			-- \
				--show-output
