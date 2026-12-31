use super::*;
impl App {
    pub(super) fn sets(&mut self, u: &mut Ui, l: &[String]) {
        u.horizontal_wrapped(|u| {
            u.selectable_value(&mut self.set, String::new(), &l[66]);
            for name in self.cfg.sets.keys() {
                u.selectable_value(
                    &mut self.set,
                    name.clone(),
                    format!("{}  {name}", icon::FOLDER),
                );
            }
        });
        card(u).show(u, |u| {
            u.set_width(u.available_width());
            u.horizontal_wrapped(|u| {
                u.add(
                    TextEdit::singleline(&mut self.new_set)
                        .desired_width(180.)
                        .hint_text(&l[29])
                        .char_limit(48),
                );
                let s = self.new_set.trim();
                if u.add_enabled(
                    !s.is_empty() && !self.cfg.sets.contains_key(s),
                    Button::new(format!("+  {}", l[29])),
                )
                .clicked()
                {
                    self.set = s.to_owned();
                    self.cfg.sets.insert(self.set.clone(), HashSet::new());
                    self.new_set.clear();
                }
                if !self.set.is_empty()
                    && u.button(format!("{}  {}", l[28], self.set)).clicked()
                    && rfd::MessageDialog::new()
                        .set_title(&l[28])
                        .set_description(&self.set)
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show()
                        == rfd::MessageDialogResult::Yes
                {
                    self.cfg.sets.remove(&self.set);
                    self.set.clear()
                }
            });
            if let Some(items) = self.cfg.sets.get_mut(&self.set) {
                u.horizontal_wrapped(|u| {
                    ComboBox::from_id_salt("member")
                        .selected_text(&self.db[self.pick].name)
                        .show_ui(u, |u| {
                            for (i, t) in self.db.iter().enumerate() {
                                u.selectable_value(&mut self.pick, i, &t.name);
                            }
                        });
                    let name = &self.db[self.pick].name;
                    if items.contains(name) {
                        if u.button(format!("−  {name}")).clicked() {
                            items.remove(name);
                        }
                    } else if u.button(&l[54]).clicked() {
                        items.insert(name.clone());
                    }
                });
            }
        });
    }
}
