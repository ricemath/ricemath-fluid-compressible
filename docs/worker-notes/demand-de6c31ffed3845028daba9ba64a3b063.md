I will continue the existing C number forms implementation without changing the task plan.
I will reproduce the retained release-header and header/export failures, then fix their causes.
I will run focused tests and relevant lint/generator checks; the full gate is reserved for the factory.
The release test already expects eight headers; the export-check unit test omits the number-forms header from its explicit list. Focused reproductions are running before that list is corrected.
