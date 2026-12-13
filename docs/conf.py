# scrap documentation build configuration file.

import os
import sys

sys.path.insert(0, os.path.abspath('.'))

# -- Project information -----------------------------------------------------

project = 'scrap'
author = 'tanaymetry'
copyright = 'Created by albert and tanay · Built with <a href="https://www.sphinx-doc.org/">Sphinx</a>'

# The short X.Y version.
version = '0.3.0'
# The full version, including alpha/beta/rc tags.
release = '0.3.0'

# -- General configuration ---------------------------------------------------

extensions = []

templates_path = ['_templates']

exclude_patterns = ['_build', 'Thumbs.db', '.DS_Store']

# The master toctree document.
master_doc = 'index'

# -- Options for HTML output -------------------------------------------------

html_theme = 'alabaster'

html_static_path = ['_static']

html_css_files = [
    'custom.css',
]

html_show_sourcelink = False
html_show_sphinx = False
html_show_copyright = True

html_theme_options = {
    'description': 'A simple, fast, and scrappy C++ package manager',
    'github_user': 'tanaymetry',
    'github_repo': 'scrap',
    'github_button': True,
    'github_type': 'star',
    'fixed_sidebar': True,
}

# -- Options for LaTeX output ---------------------------------------------

latex_elements = {
    'papersize': 'letterpaper',
    'pointsize': '10pt',
    'preamble': '',
    'figure_align': 'htbp',
}

latex_documents = [
    (master_doc, 'scrap.tex', 'scrap Documentation',
     author, 'manual'),
]

# -- Options for manual page output ---------------------------------------

man_pages = [
    (master_doc, 'scrap', 'scrap Documentation',
     [author], 1)
]

# -- Options for Texinfo output -------------------------------------------

texinfo_documents = [
    (master_doc, 'scrap', 'scrap Documentation',
     author, 'scrap', 'A simple, fast, and scrappy C++ package manager.',
     'Miscellaneous'),
]
