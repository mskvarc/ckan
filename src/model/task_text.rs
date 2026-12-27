//! The texts programs use to tell their tasks apart.

text_name! {
    /// The kind of record a task is about, such as `resource` or `package`. CKAN takes any text.
    ///
    /// ```
    /// use ckan::model::EntityType;
    ///
    /// let entity_type = EntityType::from("resource");
    /// assert_eq!(entity_type.as_str(), "resource");
    /// ```
    EntityType
}

text_name! {
    /// The kind of task, such as `datapusher`. CKAN takes any text.
    ///
    /// ```
    /// use ckan::model::TaskType;
    ///
    /// let task_type = TaskType::from("datapusher");
    /// assert_eq!(task_type.as_str(), "datapusher");
    /// ```
    TaskType
}

text_name! {
    /// What tells a task's status apart from others for the same task on the same record. CKAN takes any text.
    ///
    /// ```
    /// use ckan::model::TaskKey;
    ///
    /// let key = TaskKey::from("datapusher");
    /// assert_eq!(key.as_str(), "datapusher");
    /// ```
    TaskKey
}

text_name! {
    /// The state of a task. CKAN takes any text. The `DataPusher` writes `submitting`, `pending`, `complete` and
    /// `error`.
    ///
    /// ```
    /// use ckan::model::TaskState;
    ///
    /// let state = TaskState::from("complete");
    /// assert_eq!(state.as_str(), "complete");
    /// ```
    TaskState
}
