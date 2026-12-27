//! `organization_list`: the organizations with their fields.

use crate::{
    http::{
        SiteProfile,
        operation::{Paged, SeenItems},
    },
    model::{GroupField, GroupOrder, GroupType, List, Organization, OrganizationName, Unchecked},
};

operation! {
    /// Lists a site's organizations with their fields.
    ///
    /// Calls the `organization_list` action with `all_fields`.
    /// [`OrganizationList`](crate::http::operation::OrganizationList) returns only the names, and is much faster. From
    /// a client's handle, the builder also has `pages()`, which returns every organization, sorted by name. You can't
    /// combine it with `sort`: in any other order, organizations that rank equally could show up on two pages or on
    /// none.
    ///
    /// Followers aren't counted here: [`num_followers`](crate::model::Organization::num_followers) is always 0.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationListAllFields;
    ///
    /// let list = OrganizationListAllFields::builder()
    ///     .include_extras()
    ///     .without_dataset_count()
    ///     .limit(20)
    ///     .build();
    /// # let _ = list;
    /// ```
    OrganizationListAllFields, OrganizationListAllFieldsBuilder: "organization_list" -> Vec<Organization>;
    constant {
        /// Asks for the fields as well as the names.
        all_fields: bool = true,
    }
    optional {
        /// Only organizations with this text in their name, title or description, ignoring case.
        #[builder(into)]
        q: String,
        /// The order, by title unless the site is configured differently.
        sort: GroupOrder,
        /// The most organizations to return. Sites have their own limit, usually 25, and don't tell you when they cut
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
        /// Counts each organization's datasets. CKAN does this by default.
        #[switch(dataset_count, without_dataset_count, IncludeDatasetCount, SetIncludeDatasetCount)]
        include_dataset_count: bool,
        /// Returns each organization's extra fields.
        #[builder(with = || true)]
        include_extras: bool,
        /// Returns each organization's parents: the organizations above it.
        #[builder(with = || true)]
        include_groups: bool,
        /// Returns each organization's users.
        #[builder(with = || true)]
        include_users: bool,
    }
}

paged!(OrganizationListAllFields, OrganizationListAllFieldsBuilder, without Sort);

impl Paged for OrganizationListAllFields {
    type Item = Organization;

    // Several can share a title or have the same number of datasets, and CKAN sorts by one field only. The name is the
    // only field that's different for each of them.
    fn first(mut self, _: &SiteProfile) -> OrganizationListAllFields {
        self.sort = Some(GroupOrder::ascending(GroupField::Name));
        self
    }

    fn following(&self, page: &Vec<Organization>, _: &SiteProfile) -> Option<OrganizationListAllFields> {
        let returned = u32::try_from(page.len()).ok().filter(|&returned| returned != 0)?;
        let offset = self.offset.unwrap_or(0).checked_add(returned)?;
        // Cloned because each page is its own call.
        Some(OrganizationListAllFields {
            offset: Some(offset),
            ..self.clone()
        })
    }

    fn without_seen(mut page: Vec<Organization>, seen: &mut SeenItems) -> Vec<Organization> {
        page.retain(|organization| seen.is_new(organization.id.as_str()));
        page
    }

    fn into_items(page: Vec<Organization>) -> Vec<Organization> {
        page
    }
}
