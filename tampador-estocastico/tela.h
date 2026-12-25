#ifndef _TELA_H_
#define _TELA_H_
#include "ponto.h"
#include <ncurses.h>

 typedef struct Tela { WINDOW* tela; uint16_t* rate; } Tela;
 typedef Ponto TelaDim[];

 Tela    tela_new    (void);
 void    tela_render (Tela self);
 WINDOW* tela_ref    (Tela self);
 void    tela_drop   (Tela self);
 /* Retorna um ponto apenas, que indica os comprimentos máximos horizontal 
  * e vertical, pois, o ponto inicial seria sempre (0, 0). */
 Ponto  tela_dimensao (Tela self);
 // TelaDim tela_quadro   (Tela, TelaDim, int);
 void   tela_set_framerate(Tela self, int n);
 int sorteia_paleta_de_cor(void);

#endif
