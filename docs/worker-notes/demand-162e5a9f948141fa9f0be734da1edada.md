I will repair the author post-check findings while preserving arithmetic and public APIs.
I will remove duplicate command runners and unnecessary helper functions, and fix type annotations.
I will run focused lint, generator checks, and affected tests; the factory will run the full gate.
Read the project plan and targeted findings; five identical async runners cause duplicate and optional-type failures. Consolidating them in the existing C export checker and reusing name converters next.
