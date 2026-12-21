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

test-numeros-distintos:
	g++ -I./lib/utilitarios/include -DNDEBUG -O0 -ggdb -std=c++20 \
		-c -o build/numeros-distintos-test.o \
				numeros-distintos/main.cpp
	g++ -I./lib/utilitarios/include \
		-o bin/tests/ut-numeros-distintos \
			build/numeros-distintos-test.o \
			lib/utilitarios/build/interpola.o \
		-L lib/utilitarios/bin/static -lvisualiza -lbasico

obj-mural:
	gcc -DNDEBUG -O0 -I tampador-estocastico/ -I./lib/utilitarios/include \
		 -c -o build/mural.o tampador-estocastico/mural.c
obj-peca:
	gcc -DNDEBUG -O0 -I tampador-estocastico/ -I./lib/utilitarios/include \
		 -c -o build/peca.o tampador-estocastico/peca.c

obj-computa:
	gcc -DNDEBUG -O0 -I tampador-estocastico/ -I./lib/utilitarios/include \
		 -c -o build/computa.o tampador-estocastico/computa.c

test-tampador-estocastico: obj-peca obj-mural obj-computa
	gcc -DNDEBUG -I./lib/utilitarios/include -I./tampador-estocastico \
		 -o bin/tests/ut-tampador-estocastico tampador-estocastico/main.c \
		 build/mural.o build/peca.o build/computa.o \
	-L lib/utilitarios/bin/static \
		-lcomputa -lcolecoes -lcurses -lm -lpthread

