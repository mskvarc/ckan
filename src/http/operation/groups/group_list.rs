//! `group_list`: the names of the groups.

use crate::{
    http::{
        SiteProfile,
        operation::{Paged, SeenItems},
    },
    model::{GroupField, GroupName, GroupOrder, GroupType, List, Unchecked},
};

operation! {
    /// Lists the names of a site's groups.
    ///
    /// Calls the `group_list` action. Deleted groups aren't in the list. From a client's handle, the builder also has
    /// `pages()`, which returns every group, sorted by name. You can't combine it with `sort`: in any other order,
    /// groups that rank equally could show up on two pages or on none.
    ///
    /// ```
    /// use ckan::{
    ///     http::operation::GroupList,
    ///     model::{GroupField, GroupOrder},
    /// };
    ///
    /// let list = GroupList::builder()
    ///     .sort(GroupOrder::descending(GroupField::Name))
    ///     .limit(100)
    ///     .build();
    /// # let _ = list;
    /// ```
    GroupList, GroupListBuilder: "group_list" -> Vec<GroupName>;
    optional {
        /// Only groups with this text in their name, title or description, ignoring case.
        #[builder(into)]
        q: String,
        /// The order, by title unless the site is configured differently.
        sort: GroupOrder,
        /// The most groups to return. Sites have their own limit, usually 1000, and don't tell you when they cut the
        /// list short because of it. With 0 there's no limit at all, not even the site's own, and you get everything.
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
    }
}

paged!(GroupList, GroupListBuilder, without Sort);

impl Paged for GroupList {
    type Item = GroupName;

    // Several can share a title or have the same number of datasets, and CKAN sorts by one field only. The name is the
    // only field that's different for each of them.
    fn first(mut self, _: &SiteProfile) -> GroupList {
        self.sort = Some(GroupOrder::ascending(GroupField::Name));
        self
    }

    fn following(&self, page: &Vec<GroupName>, _: &SiteProfile) -> Option<GroupList> {
        let returned = u32::try_from(page.len()).ok().filter(|&returned| returned != 0)?;
        let offset = self.offset.unwrap_or(0).checked_add(returned)?;
        // Cloned because each page is its own call.
        Some(GroupList {
            offset: Some(offset),
            ..self.clone()
        })
    }

    fn without_seen(mut page: Vec<GroupName>, seen: &mut SeenItems) -> Vec<GroupName> {
        page.retain(|name| seen.is_new(name.as_str()));
        page
    }

    fn into_items(page: Vec<GroupName>) -> Vec<GroupName> {
        page
    }
}
