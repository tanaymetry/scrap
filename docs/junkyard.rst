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

Live catalogue
--------------

The list below is fetched live from the junkyard repo — the same data ``scrap list`` shows:

.. raw:: html

   <div id="junkyard-list">
     <p>Loading catalogue...</p>
   </div>
   <script>
     (function() {
       var el = document.getElementById('junkyard-list');
       var url = 'https://raw.githubusercontent.com/tanaymetry/scrap/junkyard/catalogue.toml';

       fetch(url)
         .then(function(r) { return r.text(); })
         .then(function(text) {
           var libs = [];
           var blocks = text.split(/\[\{2\}library\s*\{\{2\}\]/);
           blocks.forEach(function(block) {
             var nameM = block.match(/name\s*=\s*"([^"]+)"/);
             var gitM = block.match(/git\s*=\s*"([^"]+)"/);
             var tagM = block.match(/default-tag\s*=\s*"([^"]+)"/);
             if (nameM && gitM) {
               libs.push({
                 name: nameM[1],
                 git: gitM[1],
                 tag: tagM ? tagM[1] : ''
               });
             }
           });
           libs.sort(function(a, b) { return a.name.localeCompare(b.name); });

           var html = '<table border="1" cellpadding="4" cellspacing="0"><tr><th>Package</th><th>Version</th><th>Git</th></tr>';
           libs.forEach(function(l) {
             html += '<tr><td><code>' + l.name + '</code></td><td>' + l.tag + '</td><td>' + l.git + '</td></tr>';
           });
           html += '</table>';
           el.innerHTML = html;
         })
         .catch(function() {
           el.innerHTML = '<p>Failed to load catalogue. Try <code>scrap list</code> instead.</p>';
         });
     })();
   </script>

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
