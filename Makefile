
VERSAO = 1.3.0

backups:
	@ls -1 -s -h ../versões/primos*

salva:
	@tar --exclude=target -cvf \
		../versões/primos.v$(VERSAO).tar data/ src/ Cargo.toml Makefile


TodosTestesUnitarios = IntervalosDe ComparacaoVelocidades aumentoDeThreads \
							  inversao8Bytes visualizaAtualByteOrder \
							  tamanho_em_bytes_de_algumas_estruturas \
							  serializacao_de_InfoDeProcessamento
							  
TestesConsomemAlgumTempo = ambasMesmosAchados metadeDoTempo \
									analiseEficiencia novoVarredorParalelo \
							  		construcaodeVarreduraViaForque

TesteQueConsomeTempoECPU = processamentoRealmenteBastantesPrimos \
									verificacao_do_consumo_de_cpu

TesteComLongTempoECpuESaidaInstantanea = \
	visualizando_a_info_durante_o_processamento 

$(TodosTestesUnitarios):
	@cargo test --offline -- --show-output $@

$(TestesConsomemAlgumTempo):
	@cargo test --offline -- --nocapture --show-output $@

$(TesteQueConsomeTempoECPU):
	@cargo test --offline -- --show-output $@

$(TesteComLongTempoECpuESaidaInstantanea):
	@RUST_BACKTRACE=1 cargo test --offline -- --nocapture --show-output $@
