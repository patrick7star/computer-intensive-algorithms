#include "tela.h"
// Biblioteca padrão do C:
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
// Bibliotecas externas:
#include "aleatorio.h"
// Bibliotecas do Linux(API glibc):
// Demais módulos do projeto:

static void inicia_paleta_de_cores(void);
static void configuracao_da_janela(void);

const int   INTERVALO   = 800;
const char* NOME_DO_APP = "Tampador Estocástico";
// Constantes de outra estirpe.
#define PALETA_INICIO 500
#define PALETA_FIM 500 + 255


Tela tela_new(void)
{
   WINDOW* screen = initscr();
   int x = strlen(NOME_DO_APP);
   int X = getmaxx(screen);
   const int size = sizeof(uint16_t);
   uint16_t* rate = malloc(size);
   const char TAB = ' ';

   // Configura a jenala e inicia o sistema de cores.
   configuracao_da_janela();
   box(screen, 0, 0);
   mvaddch(0, (X - x) / 2, TAB);
   addstr(NOME_DO_APP);
   addch(TAB);
   *rate = INTERVALO;

   return (Tela){screen, rate};
}

void tela_render(Tela self)
   { refresh(); napms(*(self.rate)); }

WINDOW* tela_ref(Tela self)
   {  return self.tela; }

void tela_drop(Tela self) { 
   free(self.rate);
   endwin(); 
   puts("Instância de tela encerrada com sucesso."); 
}

Ponto tela_dimensao(Tela self)
{
   WINDOW* j = self.tela;

   point_new(getmaxy(j), getmaxx(j));
}

void tela_set_framerate(Tela self, int tempo)
{
   const int MIN_TEMPO = 20;
   const int MAX_TEMPO = 3e3L;

   if (tempo >= MIN_TEMPO && tempo <=MAX_TEMPO)
      *(self.rate) = tempo;
}

int sorteia_paleta_de_cor(void)
   { return inteiro_positivo(PALETA_INICIO, PALETA_FIM); }

#ifdef __unit_tests__
#include "aleatorio.h"
#include "computa.h"
#include "teste.h"

TESTE borbulha_palavras_na_tela_ncurses(void)
{
   Tela instancia = tela_new();
   const int MAXIMO = 100;
   int n = 0xabcdef, comprimento;
   char* word = NULL;
   Ponto coord;
   Ponto inicio = point_new(0, 0);
   Ponto fim = tela_dimensao(instancia);
   
   tela_set_framerate(instancia, 350);

   for (n = 0; n < MAXIMO; n++)
   {
      word = palavra_aleatoria(); 
      coord = ponto_aleatorio(inicio, fim);
      comprimento = strlen(word);

      while (coord.x + comprimento >= fim.x)
         coord = ponto_aleatorio(inicio, fim);

      mvaddstr(coord.y, coord.x, word);
      free(word);
      tela_render(instancia);
   }
   tela_drop(instancia);
}

TESTE amplitude_do_sorteio_de_paletas(void)
{
   for (auto n = 0; n < 100; n++)
   {
      if (n % 12 == 0)
         putchar('\n');
      printf("\t\b\b\b- %d", sorteia_paleta_de_cor());
   }
}

int main(int qtd, char* args[], char* env[]) 
{
   executa_testes_b(
      true, 2, 
         Unit(borbulha_palavras_na_tela_ncurses, false),
         Unit(amplitude_do_sorteio_de_paletas, true)
      );
   return EXIT_SUCCESS;
}
#endif

static void inicia_todas_cores_disponiveis(void)
{
   int r, g, b, n = 8;

   do {
      r = inteiro_positivo(0, 1000);
      g = inteiro_positivo(0, 1000);
      b = inteiro_positivo(0, 1000);

      init_color(n, r, g, b);
      n++;

   } while (n < COLORS);
}

static void inicia_paleta_de_cores(void)
{
   int n = 8;

   // Inicialização das paletas de cores.
   init_pair(0, COLOR_WHITE,   COLOR_WHITE);
   init_pair(1, COLOR_MAGENTA, COLOR_MAGENTA);
   init_pair(2, COLOR_YELLOW,  COLOR_YELLOW);
   init_pair(3, COLOR_BLUE,    COLOR_BLUE);
   init_pair(4, COLOR_CYAN,    COLOR_CYAN);
   init_pair(5, COLOR_RED,     COLOR_RED);
   init_pair(6, COLOR_GREEN,   COLOR_GREEN);
   init_pair(7, COLOR_BLACK,   COLOR_BLACK);

   inicia_todas_cores_disponiveis();

   for (n = 8 ; n < PALETA_FIM; n++)
      init_pair(n, n, n);
}

static void configuracao_da_janela(void)
{
   start_color();
   use_default_colors();
   noecho();
   nocbreak();
   curs_set(0);
   inicia_paleta_de_cores();
}

