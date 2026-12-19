/* É muito interessante contar todos números inteiros positivos com algarismos
 * distintos. Isso dito de 10 à 100, ou 100 à 1000. Vamos generalizar a tese
 * e buscar uma variação até o máximo que o computador pode processar.
 */

// Biblioteca padrão do C++:
#include <iostream>
#include <ranges>
#include <vector>
#include <set>
#include <iomanip>
#include <thread>
#include <chrono>
#include <fstream>
#include <array>
#include <memory>
#include <filesystem>
// Biblioteca padrão do C:
#include <csignal>
#include <cstdlib>
#include <cassert>
// Bibliotecas externas:
#include "interpola.hpp"

using namespace std;

size_t contagem_de_todos_numeros_distintos_ate_mil(void);
static vector<int> extrai_os_algarimos(size_t);
static bool tem_apenas_numeros_distintos(vector<int>&&);

const string CAMINHO_BANCO{"./data/finalizado-em-dnad.dat"};
static size_t* INTEIRO = nullptr;
constexpr int N = 300;

class Estatistica {
 private:
   array<size_t, N> totalidade;
   array<size_t, N> contabilizados;
   int cursor = 0x00000000;

   void copia_os_finais_no_comeco()
   {
   /* Por ser uma array fixa, ao acabar o espaço, ele reseta o cursor ao
    * começo, enquanto copias os valores no final dela, que obviamente são
    * os mais atuais. */
      (*this).totalidade[1] = (*this).totalidade[N - 1];
      (*this).contabilizados[1] = (*this).totalidade[N - 1];
      (*this).totalidade[0] = (*this).totalidade[N - 2];
      (*this).contabilizados[0] = (*this).totalidade[N - 2];
      // Reseta cursor ao começo.
      (*this).cursor = 2;
   }

 public:
   Estatistica() {
      cout << "Instância para coletar informação criada.\n";

      uninitialized_fill(
         (*this).contabilizados.begin(), 
         (*this).contabilizados.end(), 0
      );
      uninitialized_fill(
         (*this).totalidade.begin(), 
         (*this).totalidade.end(), 1
      );
      (*this).cursor = 0;
   }

   void coletar(size_t t, size_t a) 
   {
   /* Registra atual valores do número procesado, e também o a quantia de
    * números com algarismos distintos que foram contabilizados. */
      int p = this->cursor;

      if (p == 300) {
         (*this).copia_os_finais_no_comeco();
         (*this).coletar(t, a);
         return;
      }

      (*this).totalidade[p] = t;
      (*this).contabilizados[p] = a;
      (*this).cursor += 1;
   }

   double percentual_dos_encontrados()
   {
   // Baseado na última varredura, qual o percentual de números distintos que
   // foram encontrados.
      int m = (*this).cursor - 1;
      int n = (*this).cursor - 2;
      double fo, f, x, xo;

      if ((*this).cursor < 2)
         { m = 1; n = 0; }

      f = static_cast<double>((this->contabilizados[m]));
      fo = static_cast<double>(this->contabilizados[n]);
      x = static_cast<double>(this->totalidade[m]);
      xo = static_cast<double>(this->totalidade[n]);

      return (f - fo) / (x - xo) * 100.0;
   }
};


void a_extracao_generalista_de_algarismos(void)
{
   for (auto x: extrai_os_algarimos(1234))
      cout << x << '\t';
   cout << endl;
   for (auto x: extrai_os_algarimos(123))
      cout << x << '\t';
   cout << endl;
   for (auto x: extrai_os_algarimos(12))
      cout << x << '\t';
   cout << endl;
   for (auto x: extrai_os_algarimos(1))
      cout << x << '\t';
   cout << endl;
}

void prototipo_da_processamento_de_variados_numeros(void)
{
   for (auto X: ranges::iota_view(1, 100))
   {
      auto algs = extrai_os_algarimos(X);
      auto conclusao = tem_apenas_numeros_distintos(move(algs));
      auto conclusastr = (conclusao ? "true": "false");

      cout << X << '\t' << conclusastr << endl;
   }
}

size_t carrega_ultimo_numero_lido(void)
{
/* Obtém, se possível, o último número que foi registrado no antigo
 * processamento ocorrido. */
   using namespace filesystem;

   if (!exists(path(CAMINHO_BANCO)))
      return 1;

   ios_base::openmode mode = ios::binary | ios::in;
   fstream stream(CAMINHO_BANCO, mode);
   size_t buffer = 0xffffffffffffffff;
   char* buffer_ptr = reinterpret_cast<char*>(&buffer);

   stream.read(buffer_ptr, sizeof(buffer));
   return buffer;
}

void guarda_ultimo_numero_lido(size_t input)
{
// Guarda o último número que foi processado.
   ios_base::openmode modo = ios::binary | ios::out;
   fstream banco(CAMINHO_BANCO, modo);
   char* bytes = (char*)(&input);

   banco.write(bytes, sizeof(input));
}

void conclusao_do_programa(int sinal)
{
   cout << "Processo terminado em " << *INTEIRO << ".\n";
   guarda_ultimo_numero_lido(*INTEIRO);
   exit(EXIT_SUCCESS);
}

int main(int total, char* args[], char* envs[]) 
{
   #if defined(__unit_tests__) && defined(__linux__)
      prototipo_da_processamento_de_variados_numeros();
      a_extracao_generalista_de_algarismos();
   #else
      Estatistica info;
      size_t contagem = 0;
      size_t inteiro = carrega_ultimo_numero_lido();
      bool processo_terminado = false;
      jthread monitor ([&]{
         const auto TIME = chrono::milliseconds(N / 3);
         const bool PROCESSO_INFINITO = true;

         do {
            auto inteirostr = idiomatico::legivel::valor(inteiro);

            cout << "Números com algarismos distintos até " 
                 << inteirostr << " são " << contagem << "(~"
                 << setprecision(3) << info.percentual_dos_encontrados()
                 << "%)" << "." << endl;
            cout.flush();
            this_thread::sleep_for(TIME);

         } while(PROCESSO_INFINITO);
      });
      jthread coletador([&]{
         do {
            info.coletar(inteiro, contagem); 
            this_thread::sleep_for(chrono::milliseconds(N / 4));
         } while(true);
      });

      cout << "Último número lido: " << inteiro << endl;
      signal(SIGINT, conclusao_do_programa);
      signal(SIGQUIT, conclusao_do_programa);
      // Começando à partir do próximo.
      inteiro++;
      // Referência para fora desta função, assim tem o valor quando o sinal
      // ocorrer.
      INTEIRO = &inteiro;

      do {
         auto algs = extrai_os_algarimos(inteiro);

         if (tem_apenas_numeros_distintos(move(algs)))
            contagem++;
         // Pŕoximo número a ser analizado.
         inteiro++;

      } while(true);
   #endif
}

static vector<int> extrai_os_algarimos(size_t input)
{
/* Extrai todos algarismos percententes ao número. Ele não deixa elas 
 * arranjadas na lista de forma "ordenada", digo, da esquerda prá direita.
 * Baseado na aplicação aqui, não acho que mude alguma ela está na ordem
 * invertida ou não. Por isso, não aplicarei qualquer algoritmo para fazer
 * tal, apenas que futuramente queira intencionamente despediçar ciclos de
 * CPU. */
   vector<int> output;

   while (input > 0)
   {
      output.push_back(input % 10); 
      input = input / 10;
   }
   return output;
}

static bool tem_apenas_numeros_distintos(vector<int>&& input)
{
/* O método de verificar se eles são distintos é, inserir os elementos da 
 * array dinâmica num conjunto, e no final verifica se eles tem a mesma
 * quantia de elementos. */
   set<int> algarismos(input.cbegin(), input.cend()); 

   #ifdef NDEBUG
   cout << "Conjunto: " << algarismos.set() 
        << "\tArray: " << input.size()
        << endl;
   #endif
   return input.size() == algarismos.size();
}
