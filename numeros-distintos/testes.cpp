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

using namespace std;

TESTE a_extracao_generalista_de_algarismos(void)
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

TESTE prototipo_da_processamento_de_variados_numeros(void)
{
   for (auto X: ranges::iota_view(1, 100))
   {
      auto algs = extrai_os_algarimos(X);
      auto conclusao = tem_apenas_numeros_distintos(move(algs));
      auto conclusastr = (conclusao ? "true": "false");

      cout << X << '\t' << conclusastr << endl;
   }
}

#if defined(NDEBUG) && defined(__linux__)
int main(int total, char* args[], char* envs[]) 
{
   using namespace cru;

   executa_testes_b(
      true, 2,
         Unit(prototipo_da_processamento_de_variados_numeros, true),
         Unit(a_extracao_generalista_de_algarismos, true)
         );
}
#endif

