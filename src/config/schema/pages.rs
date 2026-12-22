//! Páginas de um perfil: criar, duplicar, mover, excluir e andar entre elas.
use super::*;

impl Profile {
    /// Dá para remover a página? A última que não é pasta fica: sem ela não há aba para abrir.
    pub fn can_remove_page(&self, index: usize) -> bool {
        self.pages
            .iter()
            .enumerate()
            .any(|(i, p)| i != index && !p.folder)
            && index < self.pages.len()
    }

    /// Remove a página; recusa se for a última. Ações que apontavam para ela são desativadas.
    pub fn remove_page(&mut self, index: usize) -> bool {
        if !self.can_remove_page(index) {
            return false;
        }
        let id = self.pages.remove(index).id;
        for b in self.pages.iter_mut().flat_map(|p| p.buttons.iter_mut()) {
            reset_targets(
                b,
                |a| matches!(a, ButtonAction::SwitchPage { page } if *page == id),
            );
        }
        if index < self.active_page {
            self.active_page -= 1;
        }
        self.active_page = self.active_page.min(self.pages.len() - 1);
        true
    }

    /// Cópia da página logo depois dela, já aberta. A cópia de uma pasta é uma página comum:
    /// nenhuma tecla leva até ela.
    pub fn duplicate_page(&mut self, index: usize, name: &str) {
        let Some(mut page) = self.pages.get(index).cloned() else {
            return;
        };
        page.id = self.next_page_id();
        page.name = name.into();
        page.folder = false;
        self.pages.insert(index + 1, page);
        self.active_page = index + 1;
    }

    /// Página vizinha nas abas (`delta` = -1 ou 1), pulando as pastas, que não são abas.
    pub fn page_neighbor(&self, index: usize, delta: isize) -> Option<usize> {
        if self.pages.get(index)?.folder {
            return None;
        }
        let mut to = index;
        loop {
            to = to.checked_add_signed(delta)?;
            if !self.pages.get(to)?.folder {
                return Some(to);
            }
        }
    }

    /// Troca a página de lugar com a vizinha (`delta` = -1 ou 1); devolve a nova posição.
    pub fn move_page(&mut self, index: usize, delta: isize) -> Option<usize> {
        let to = self.page_neighbor(index, delta)?;
        self.pages.swap(index, to);
        if self.active_page == index {
            self.active_page = to
        } else if self.active_page == to {
            self.active_page = index
        }
        Some(to)
    }

    pub fn page_index(&self, id: u64) -> Option<usize> {
        self.pages.iter().position(|p| p.id == id)
    }

    pub fn add_page(&mut self, name: &str) {
        let page = self.new_page(name);
        self.pages.push(page);
    }

    /// Página vazia com o próximo id livre deste perfil (ainda fora da lista).
    fn new_page(&self, name: &str) -> Page {
        let mut page = Page::new(name, 3, 5);
        page.id = self.next_page_id();
        page
    }

    fn next_page_id(&self) -> u64 {
        self.pages.iter().map(|p| p.id).max().unwrap_or(0) + 1
    }

    /// Cria uma pasta que volta para a página `parent` e devolve o id dela. A tecla "Voltar" já
    /// nasce no primeiro lugar (o canto de cima, à esquerda, como no app da Elgato); é um botão
    /// comum, então dá para mudar de lugar ou de cara.
    pub fn add_folder(&mut self, name: &str, parent: u64, back_label: &str) -> u64 {
        let mut folder = self.new_page(name);
        folder.folder = true;
        if let Some(back) = folder.buttons.first_mut() {
            back.action = ButtonAction::SwitchPage { page: parent };
            back.appearance.text = back_label.into();
            back.appearance.icon = Some(BACK_ICON.into());
        }
        let id = folder.id;
        self.pages.push(folder);
        id
    }

    /// Próxima (ou anterior) página que não é pasta, em volta; a atual se não houver outra.
    pub fn step_page(&self, forward: bool) -> usize {
        let count = self.pages.len();
        let current = self.active_page.min(count.saturating_sub(1));
        (1..count)
            .map(|step| {
                if forward {
                    (current + step) % count
                } else {
                    (current + count - step) % count
                }
            })
            .find(|&i| !self.pages[i].folder)
            .unwrap_or(current)
    }
}
