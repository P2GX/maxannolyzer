# User guide

## Before you start

You need three files:

- `hp.json`, from <http://purl.obolibrary.org/obo/hp.json>
- `maxo.json`, from <http://purl.obolibrary.org/obo/maxo.json>
- the annotation file, `maxo_diagnostic_annotations.tsv`, from
  [maxo-annotations](https://github.com/monarch-initiative/maxo-annotations)

To begin an empty annotation file instead, create a text file with these three lines. The third
line is separated by tab characters.

```text
#description: MAxO/HPO curation file: diagnostic observability of HPO terms
#version: 2025-05-31
hpo_id	hpo_label	predicate_id	maxo_id	maxo_label	creator_id
```

On the **Start** page, enter your [ORCID](https://orcid.org/). It is recorded with every
annotation you add. On the **Files** page, load the three files. The app remembers them.

## HPO → MAxO

Choose a phenotype by typing part of its name, or press **Next unannotated**.

- **Use parent** moves to the parent term.
- **Copy term** copies the ID and label.
- **Copy prompt** copies a question about diagnostic tests, to paste into a language model.
  Check what it answers, including every reference.
- **Skip** sets the term aside. **Skipped terms** lists the ones that still need an annotation.

The table shows the existing annotations. **More specific…** replaces a MAxO term with one of the
terms below it, and the bin deletes an annotation.

To add an annotation, choose a MAxO term and the relation (**Observable** or **Prenatal**), then
press **Add annotation**. With **Include HPO descendants**, every term below the phenotype gets
the same annotation, so check first that the test suits all of them.

If MAxO has no suitable term, **Suggest new MAxO term** opens a pre-filled request on the
[MAxO issue tracker](https://github.com/monarch-initiative/MAxO/issues). You submit it there.

## MAxO → HPO

Choose a medical action, then add the phenotypes that it can observe.

## Saving

Nothing is written until you press **Save**. This includes deleted annotations and skipped terms.
The app asks before closing with unsaved changes. Keep the annotation file under version control,
so that you can review changes before committing them.

## Updating to a new ontology release

1. Load the new `hp.json` or `maxo.json` on the **Files** page.
2. On the **Status** page, press **Check for updates**.
3. Review the list. Replaced terms can be broader than the old ones.
4. Press **Apply**, then **Save**.

Obsolete terms without a replacement are listed separately for you to decide on.

## Analysis

The **Analysis** page shows the number of HPO terms per MAxO term, annotations per organ system,
and MAxO terms per HPO term. Each chart can be saved as PNG or PDF, and each table copied into a
spreadsheet. Exported figures have no titles or notes, so describe them in your figure legend.

## Where the app keeps its settings

The folder `.maxodx-curator` in your home directory holds `settings.toml` and the list of skipped
terms, `omitted_hpo_terms.txt`.
