/*   O objetivo do programa é preencher todos os buracos presentes na tela
 * por tentativa e erro. Todo tentativa se dará por meio de um sorteio de 
 * par ordenado aleatório. Ele não verificará se tal lacuna já foi preenchida,
 * apenas se todas as lacunas foram. Óbvio que haverá informações e dados
 * para das lacunas preenchidas, mas o lançamento de uma nova não será 
 * computada com base nesta informação. Isso é claro, só é necessário para
 * o o progresso do algoritmo. Também, o números de lacunas a serem totalmente
 * preenchidas dependente exclusivamente da dimensão do terminal utilizado,
 * se ele é maior ou menor, fica em quanto o usuário que lançou o programa o
 * fez.
 *   A interface do programa, inicialmente, será feita por meio do ncurses.
 * Cada lacuna será um caractére, colorido ou não. Futuramente, também será
 * transportado para modo de texto, ou seja, sem visualização, apenas o 
 * progresso. E também, interface gŕafica, apesar de este último complicar
 * bem o código, já que será baseado na área que um poligôno retângulo que 
 * tem uma abrangente intervalo de pixels.
 */

// Biblioteca padrão do C:
#include <stdlib.h>
#include <stdio.h>
#include <time.h>
#include <string.h>
// Bibliotecas externas:
#include "ponto.h"
#include "listaarray_ref.h"
#include "dados-testes.h"
#include "aleatorio.h"
// Bibliotecas do Linux(API glibc):
#include <ncurses.h>
#include <pthread.h>
// Demais módulos do projeto:
#include "modelos.h"
#include "computa.h"
#include "tela.h"


int main(int qtd, char* args[], char* env[]) 
{
   Tela tela = tela_new();
   Mural area = mural_new(tela_ref(tela));
   pthread_t filler;

   pthread_create(&filler, NULL, preenche_todas_lacunas, &area);

   for (auto i = 0; i < 5; i++)
   {
      mural_render(area);
      tela_render(tela);
   }

   pthread_join(filler, NULL);
   mural_drop(area);
   tela_drop(tela);

   #ifndef NDEBUG
   puts("Compilou com total sucesso.");
   #endif

   return EXIT_SUCCESS;
}
