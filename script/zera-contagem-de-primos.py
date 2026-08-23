"""
 Reseta a contagem do último primo verificado para o primeiro primo positivo.
 Um jeito fácil de resetar a contagem. Bem útil para realização de testes
 enquanto programa-se. Também retira-se o fardo de ter que excluir o 
 arquivo toda vez que quizer o mesmo efeito.
"""
from pathlib import (Path)

CAMINHO_BDD = Path("./data/onde-parou.dat")


if CAMINHO_BDD.exists():
   with open(CAMINHO_BDD, "wb") as stream:
      stream.write((2).to_bytes(length=8, byteorder="little"))
      print("Valor do primo contado reiniciado com sucesso.")
else:
   pritn("O arquivo nem existe.")
