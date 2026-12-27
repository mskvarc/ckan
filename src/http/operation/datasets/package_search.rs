//! `package_search`: finding datasets by what's in them.

use crate::{
    http::{
        SiteProfile,
        operation::{Paged, SeenItems},
    },
    model::{Dataset, FacetField, FacetLimit, FoundDatasets, List, OtherFields},
    query::solr::{Order, Query, Sort},
};

operation! {
    /// Searches the datasets of a site.
    ///
    /// Calls the `package_search` action, which is open to everyone. Without arguments it finds every public dataset
    /// and returns 10 of them. From a client's handle, the builder also has `pages()`, which returns all of them.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::PackageSearch,
    ///     query::solr::{Order, field, text},
    /// };
    ///
    /// let search = PackageSearch::builder()
    ///     .q(text("air quality"))
    ///     .fq_list([
    ///         field("organization").is("environment-agency"),
    ///         field("res_format").any_of(["CSV", "JSON"]),
    ///     ])
    ///     .sort([Order::descending("metadata_modified")])
    ///     .facet_field(["tags"])
    ///     .rows(20)
    ///     .build();
    /// # let _ = search;
    /// ```
    PackageSearch, PackageSearchBuilder: "package_search" -> FoundDatasets;
    optional {
        /// What to look for. It decides which datasets are found and, unless you set `sort`, in what order.
        q: Query,
        /// What the datasets also have to match. This doesn't change their order.
        #[builder(into)]
        fq_list: List<Query>,
        /// The order of the datasets. Without one, a site puts the best matches first, and then the ones that changed
        /// most recently.
        #[builder(into)]
        sort: Sort,
        /// The most datasets to return, 10 by default. Sites have their own limit, usually 1000, and don't tell you
        /// when they cut the list short because of it.
        rows: u32,
        /// How many datasets to skip at the start.
        start: u32,
        /// The fields whose values are counted, over all the datasets that are found.
        #[builder(into)]
        #[serde(rename = "facet.field")]
        facet_field: List<FacetField>,
        /// The most values to return for each field. You get the ones that the most datasets have.
        #[builder(into)]
        #[serde(rename = "facet.limit")]
        facet_limit: FacetLimit,
        /// How many datasets must have a value for it to be returned.
        #[serde(rename = "facet.mincount")]
        facet_mincount: u32,
        /// Also finds drafts: your own, or everyone's if you're a sysadmin.
        #[builder(with = || true)]
        include_drafts: bool,
        /// Also finds deleted datasets, on a site that keeps them in its search index.
        #[builder(with = || true)]
        include_deleted: bool,
        /// Also finds the private datasets you may see.
        #[builder(with = || true)]
        include_private: bool,
        /// Returns the datasets with CKAN's own fields instead of the ones that a plugin of the site defines.
        #[builder(with = || true)]
        use_default_schema: bool,
        /// Arguments for the site's plugins, such as `ext_bbox` for the `spatial_query` plugin.
        extras: OtherFields,
        /// The fields to look for the words of `q` in, each with a weight, instead of the ones CKAN uses. Like `mm`,
        /// `tie` and `bf`, this is a parameter of the Solr query parsers `dismax` and `edismax`. CKAN uses `dismax`
        /// when `q` has no colon in it.
        #[builder(into)]
        qf: String,
        /// How many of the words of `q` have to match.
        #[builder(into)]
        mm: String,
        /// How much a field counts when a word matches less well in it.
        tie: f64,
        /// A function whose result is added to the score for how well a dataset matches.
        #[builder(into)]
        bf: String,
        /// A function whose result multiplies the score for how well a dataset matches. Only `edismax` has it.
        #[builder(into)]
        boost: String,
        /// The Solr query parser: `dismax`, `edismax` or `lucene`.
        #[builder(into)]
        #[serde(rename = "defType")]
        def_type: String,
    }
}

paged!(PackageSearch, PackageSearchBuilder);

impl Paged for PackageSearch {
    type Item = Dataset;

    // Many datasets can match equally well or have the same title, so we let the id decide between them. If a search
    // has no order, we give it one that doesn't depend on when a dataset last changed. Otherwise a dataset that changes
    // in the meantime would move to the front and push others onto the next page.
    fn first(mut self, _: &SiteProfile) -> PackageSearch {
        let sort = self.sort.take().unwrap_or_else(|| Sort::from([Order::descending("score")]));
        self.sort = Some(sort.then(Order::ascending("id")));
        self
    }

    fn following(&self, page: &FoundDatasets, _: &SiteProfile) -> Option<PackageSearch> {
        let returned = u32::try_from(page.results.len()).ok().filter(|&returned| returned != 0)?;
        let start = self.start.unwrap_or(0).checked_add(returned)?;
        // Cloned because each page is its own call.
        (u64::from(start) < page.count).then(|| PackageSearch {
            start: Some(start),
            ..self.clone()
        })
    }

    fn without_seen(mut page: FoundDatasets, seen: &mut SeenItems) -> FoundDatasets {
        page.results.retain(|dataset| seen.is_new(dataset.id.as_str()));
        page
    }

    fn into_items(page: FoundDatasets) -> Vec<Dataset> {
        page.results
    }
}
