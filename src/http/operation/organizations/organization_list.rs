//! `organization_list`: the names of the organizations.

use crate::{
    http::{
        SiteProfile,
        operation::{Paged, SeenItems},
    },
    model::{GroupField, GroupOrder, GroupType, List, OrganizationName, Unchecked},
};

operation! {
    /// Lists the names of a site's organizations.
    ///
    /// Calls the `organization_list` action. Deleted organizations aren't in the list. From a client's handle, the
    /// builder also has `pages()`, which returns every organization, sorted by name. You can't combine it with `sort`:
    /// in any other order, organizations that rank equally could show up on two pages or on none.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::OrganizationList,
    ///     model::{GroupField, GroupOrder},
    /// };
    ///
    /// let list = OrganizationList::builder()
    ///     .sort(GroupOrder::descending(GroupField::Name))
    ///     .limit(100)
    ///     .build();
    /// # let _ = list;
    /// ```
    OrganizationList, OrganizationListBuilder: "organization_list" -> Vec<OrganizationName>;
    optional {
        /// Only organizations with this text in their name, title or description, ignoring case.
        #[builder(into)]
        q: String,
        /// The order, by title unless the site is configured differently.
        sort: GroupOrder,
        /// The most organizations to return. Sites have their own limit, usually 1000, and don't tell you when they cut
        /// the list short because of it. With 0 there's no limit at all, not even the site's own, and you get
        /// everything.
        limit: u32,
        /// How many organizations to skip at the start.
        offset: u32,
        /// Only these organizations, by name, not by id. An empty list means no condition: you get every organization.
        #[builder(into)]
        organizations: List<Unchecked<OrganizationName>>,
        /// Only organizations of this type, `organization` by default. A site has other types when a plugin defines
        /// them.
        #[builder(into)]
        #[serde(rename = "type")]
        organization_type: GroupType,
    }
}

paged!(OrganizationList, OrganizationListBuilder, without Sort);

impl Paged for OrganizationList {
    type Item = OrganizationName;

    // Several can share a title or have the same number of datasets, and CKAN sorts by one field only. The name is the
    // only field that's different for each of them.
    fn first(mut self, _: &SiteProfile) -> OrganizationList {
        self.sort = Some(GroupOrder::ascending(GroupField::Name));
        self
    }

    fn following(&self, page: &Vec<OrganizationName>, _: &SiteProfile) -> Option<OrganizationList> {
        let returned = u32::try_from(page.len()).ok().filter(|&returned| returned != 0)?;
        let offset = self.offset.unwrap_or(0).checked_add(returned)?;
        // Cloned because each page is its own call.
        Some(OrganizationList {
            offset: Some(offset),
            ..self.clone()
        })
    }

    fn without_seen(mut page: Vec<OrganizationName>, seen: &mut SeenItems) -> Vec<OrganizationName> {
        page.retain(|name| seen.is_new(name.as_str()));
        page
    }

    fn into_items(page: Vec<OrganizationName>) -> Vec<OrganizationName> {
        page
    }
}
