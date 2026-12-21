#include "modelos.h"
// Biblioteca padrão do C:
#include <stdlib.h>
#include <errno.h>
#include <string.h>
// Bibliotecas externas:
// Módulos do projeto:
#include "computa.h"



Peca peca_new(int cor, Ponto posicao)
   { return (Peca){cor, posicao}; }

void peca_draw(Peca self, WINDOW* j)
{
   int x = self.coordenada.x, 
       y = self.coordenada.y;
   int cor = self.cor;
   const char SIMBOLO = '#';

   mvaddch(y, x, SIMBOLO | COLOR_PAIR(cor));
}

Peca* peca_box(Peca Input)
{
// Copia a 'Peça' porém o resultado será alocado dinamicamente na memória.
// O chamador precisa liberar depois.
   const int size = sizeof(Peca);
   Peca* output = malloc(size); 

   if (output == NULL)
   {
      perror(strerror(errno));
      abort();
   }
   *output = Input;
   return output;
}

void peca_drop(Peca* input)
   { free(input); }
