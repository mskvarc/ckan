//! `group_list`: the groups with their fields.

use crate::{
    http::{
        SiteProfile,
        operation::{Paged, SeenItems},
    },
    model::{Group, GroupField, GroupName, GroupOrder, GroupType, List, Unchecked},
};

operation! {
    /// Lists a site's groups with their fields.
    ///
    /// Calls the `group_list` action with `all_fields`. [`GroupList`](crate::http::operation::GroupList) returns only
    /// the names, and is much faster. From a client's handle, the builder also has `pages()`, which returns every
    /// group, sorted by name. You can't combine it with `sort`: in any other order, groups that rank equally could show
    /// up on two pages or on none.
    ///
    /// Followers aren't counted here: [`num_followers`](crate::model::Group::num_followers) is always 0.
    ///
    /// ```
    /// use ckan::http::operation::GroupListAllFields;
    ///
    /// let list = GroupListAllFields::builder()
    ///     .include_extras()
    ///     .without_dataset_count()
    ///     .limit(20)
    ///     .build();
    /// # let _ = list;
    /// ```
    GroupListAllFields, GroupListAllFieldsBuilder: "group_list" -> Vec<Group>;
    constant {
        /// Asks for the fields as well as the names.
        all_fields: bool = true,
    }
    optional {
        /// Only groups with this text in their name, title or description, ignoring case.
        #[builder(into)]
        q: String,
        /// The order, by title unless the site is configured differently.
        sort: GroupOrder,
        /// The most groups to return. Sites have their own limit, usually 25, and don't tell you when they cut the list
        /// short because of it. With 0 there's no limit at all, not even the site's own, and you get everything.
        limit: u32,
        /// How many groups to skip at the start.
        offset: u32,
        /// Only these groups, by name, not by id. An empty list means no condition: you get every group.
        #[builder(into)]
        groups: List<Unchecked<GroupName>>,
        /// Only groups of this type, `group` by default. A site has other types when a plugin defines them.
        #[builder(into)]
        #[serde(rename = "type")]
        group_type: GroupType,
        /// Counts each group's datasets. CKAN does this by default.
        #[switch(dataset_count, without_dataset_count, IncludeDatasetCount, SetIncludeDatasetCount)]
        include_dataset_count: bool,
        /// Returns each group's extra fields.
        #[builder(with = || true)]
        include_extras: bool,
        /// Returns each group's parents: the groups above it.
        #[builder(with = || true)]
        include_groups: bool,
        /// Returns each group's users.
        #[builder(with = || true)]
        include_users: bool,
    }
}

paged!(GroupListAllFields, GroupListAllFieldsBuilder, without Sort);

impl Paged for GroupListAllFields {
    type Item = Group;

    // Several can share a title or have the same number of datasets, and CKAN sorts by one field only. The name is the
    // only field that's different for each of them.
    fn first(mut self, _: &SiteProfile) -> GroupListAllFields {
        self.sort = Some(GroupOrder::ascending(GroupField::Name));
        self
    }

    fn following(&self, page: &Vec<Group>, _: &SiteProfile) -> Option<GroupListAllFields> {
        let returned = u32::try_from(page.len()).ok().filter(|&returned| returned != 0)?;
        let offset = self.offset.unwrap_or(0).checked_add(returned)?;
        // Cloned because each page is its own call.
        Some(GroupListAllFields {
            offset: Some(offset),
            ..self.clone()
        })
    }

    fn without_seen(mut page: Vec<Group>, seen: &mut SeenItems) -> Vec<Group> {
        page.retain(|group| seen.is_new(group.id.as_str()));
        page
    }

    fn into_items(page: Vec<Group>) -> Vec<Group> {
        page
    }
}
