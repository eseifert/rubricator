=====
Title
=====

A sample that tries the corners of *reStructuredText*, with **strong**,
``literal``, `interpreted`, :ref:`roles <target>`, links_ and [#]_ notes.

Section
-------

- A bullet list
  over two lines.
- Another item.

1. Enumerated
#. Auto-numbered

:Field: value
:Another field: more

.. note:: An admonition.

.. code-block:: python

   def greet(name):
       return f"Hello, {name}!"

   print(greet("world"))

.. code:: rust

    fn main() {}

.. sourcecode:: nolang

   not highlighted

Literal block::

    raw   text

.. _links: https://example.org
.. [#] A footnote.
.. |sub| replace:: substitution

+-----+-----+
| a   | b   |
+-----+-----+
