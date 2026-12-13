Quick Start
===========

.. code-block:: bash

   scrap new myapp
   cd myapp
   scrap add fmt
   scrap add nlohmann_json
   scrap build

Edit ``src/main.cpp`` and ``#include`` your libraries right away:

.. code-block:: cpp

   #include <fmt/core.h>
   #include <nlohmann/json.hpp>

   int main() {
       nlohmann::json data = {{"tool", "scrap"}, {"fast", true}};
       fmt::print("Hello from {}!\n", data.dump());
       return 0;
   }

Then run it:

.. code-block:: bash

   scrap run

Or initialize Scrap in an existing directory without creating a new folder:

.. code-block:: bash

   scrap init
   scrap init myproject
