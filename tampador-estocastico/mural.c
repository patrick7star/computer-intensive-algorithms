#include "modelos.h"
// Biblioteca padrão do C:
#include <stdlib.h>


Mural mural_new(WINDOW* In)
{
// O novo Mural segue a janela instanciada do ncurses, no caso sua dimensão.
   Mural self;
   uint16_t X, Y;
   Ponto a, b;
   const char CHAR = '+';

   X = getmaxx(In) - 4;
   Y = getmaxy(In) - 4;
   a = cria_ponto(3, 3);
   b = cria_ponto(Y, X);
   self.lista = cria_al();
   self.limites[0] = a;
   self.limites[1] = b;
   self.tela = In;

   // Mostrando a delimitação das lacunas.
   mvhline(a.y - 1, a.x, CHAR, b.x - a.x + 1);
   mvhline(b.y + 1, a.x, CHAR, b.x - a.x + 1);
   mvvline(a.y - 1, a.x - 1, CHAR, b.y - a.y + 3);
   mvvline(a.y - 1, b.x + 1, CHAR, b.y - a.y + 3);
   
   // Aproveita, e desenha a borda da tela.
   box(self.tela, 0, 0);

   return self;
}

void mural_render(Mural self)
{
/* Constrói toda parte do mural. Ele desenha as 'Peças', então rendereiza
 * objetos desenhados e as cores. */
   Vec list = self.lista;
   int n, T = length_al(list); 
   GenT obj = NULL;
   WINDOW* tela = self.tela;
   Peca* ptr = NULL;

   for (n = 0; n < T; n++) 
   {
      obj = get_al(list, n);
      ptr = (Peca*)obj;
      peca_draw(*ptr, tela);
   }
   refresh();
}

bool mural_contains(Mural self, Peca In)
{
// Verifica se a 'Peça' já foi adicionada no 'Mural'.
   Vetor list = self.lista;
   int m, amount = length_al(list);
   Ponto a, b;
   GenT X = NULL;
   Peca* x = NULL;
   
   for (m = 0; m < amount; m++)
   {
      X = get_al(list, m);
      x = (Peca*)X;
      a = (*x).coordenada;
      b = In.coordenada;

      if (eq_ponto(a, b))
         return true;
   }
   return false;
}

bool mural_add(Mural self, Peca In)
{
/* Tenta adicionar a 'Peça' dada. Se a posição já está preenchida, a inserção
 * é imediatamente recusada. */
   int size = sizeof(Peca);
   Peca* obj = malloc(size);
   Vetor lista = self.lista;
   
   if (!mural_contains(self, In))
      { push_al(lista, peca_box(In)); return true; }
   return false;
}

void mural_drop(Mural self) 
{ 
/* Libera o mural. Como há uma lista dinâmica nele, está que por sim já tráz
 * partes alocadas dinamicamente nela. O objeto que ela retém também é alocada
 * dinâmicamente. Tudo é liberado! */
   GenT obj = NULL;
   int count = 0;

   while (!empty_al(self.lista))
   {
      obj = pop_al(self.lista);
      free(obj);
      count++;
   }
   #ifdef NDEBUG
   printf("Todos %d liberados.\n", count);
   #endif
   destroi_al(self.lista); 
}

