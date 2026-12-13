Junkyard (Library Index)
========================

Scrap resolves named libraries (``scrap add fmt``) from the dedicated
``junkyard`` branch, fetched and cached locally in ``~/.scrap/junkyard/``.

Listing packages
----------------

List all available packages:

.. code-block:: bash

   scrap list

Search/filter packages by name (substring match, case-insensitive):

.. code-block:: bash

   scrap list json

Adding from the junkyard
------------------------

.. code-block:: bash

   scrap add fmt
   scrap add nlohmann_json

Adding custom Git libraries
---------------------------

Any Git-hosted C++ library works out of the box:

.. code-block:: bash

   scrap add catch2 --git https://github.com/catchorg/Catch2.git --tag v3.7.1
   scrap add mylib --git https://github.com/user/mylib.git --include src

When ``--git`` is provided, the library name is optional. If omitted, Scrap
derives it from the repository URL (e.g. ``catchorg/Catch2.git`` becomes
``catch2``).

Adding local libraries
----------------------

Add a C++ library that already exists on your system:

.. code-block:: bash

   scrap add mylib --local /home/user/libs/mylib
   scrap add --local ./vendor/foo                 # name → foo
   scrap add mylib --local /path/to/lib --include src

Refreshing the index
--------------------

Re-fetch library metadata from the ``junkyard`` branch instead of using the
local cache:

.. code-block:: bash

   scrap add <name> --refresh
