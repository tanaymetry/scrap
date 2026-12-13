Installation
============

Via Cargo
---------

If you have Rust and Cargo installed:

.. code-block:: bash

   cargo install --git https://github.com/tanaymetry/scrap.git

Verify the installation:

.. code-block:: bash

   scrap --version

Via install.sh (no cargo required)
----------------------------------

If you don't have Rust/Cargo installed, download a pre-built binary from
GitHub Releases:

.. code-block:: bash

   curl -fsSL https://raw.githubusercontent.com/tanaymetry/scrap/main/install.sh | sh

Or:

.. code-block:: bash

   wget -qO- https://raw.githubusercontent.com/tanaymetry/scrap/main/install.sh | sh

The script detects your OS and architecture, downloads the matching binary, and
installs it to ``~/.local/bin`` (or ``$SCRAP_INSTALL_DIR`` if set).

Supported: Linux, macOS, Windows (Git Bash / MSYS2 / WSL) on x86_64 and
aarch64.

Update scrap
------------

.. code-block:: bash

   scrap -U

   # or

   scrap --update
