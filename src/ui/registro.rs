//! Tela do Registro: título, descrição Markdown (abas Editar/Visualizar), Atividades com formulário no painel
//! lateral (decisão #13) e Entidades/Agentes só leitura. Abas "Registro | Grafo" e menu Exportar (decisão #15).
use super::{Acao, App, Ir, Tela, atividade, data, grafo, icone, nome, selo_status};
use crate::{
    export,
    model::{self, Documento, Status},
};
use eframe::egui::{self, RichText};
use egui_commonmark::CommonMarkViewer;

impl App {
    pub(super) fn tela_registro(&mut self, ui: &mut egui::Ui) -> Option<Acao> {
        let Tela::Registro(e) = &mut self.tela else { return None };
        let arquivo = self.arquivos.iter().find(|a| a.doc.registro.id == e.id).map(nome).unwrap_or_default();
        let invalido = model::validar(&e.doc).err();
        let mut acao = None;

        ui.horizontal(|ui| {
            if ui.button(format!("{} Registros", icone::VOLTAR)).clicked() {
                acao = Some(Acao::Ir(Ir::Lista));
            }
            ui.separator();
            selo_status(ui, e.doc.registro.status);
            if e.sujo {
                ui.label(RichText::new(format!("{} não gravado", icone::PENDENTE)).color(ui.visuals().warn_fg_color));
            }
            ui.separator();
            if let Some(m) = exportar(ui, &e.doc) {
                self.msg = m;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(format!("{} Excluir", icone::EXCLUIR)).clicked() {
                    acao = Some(Acao::Excluir);
                }
                if e.doc.registro.status == Status::Rascunho
                    && ui.add_enabled(invalido.is_none(), egui::Button::new(format!("{} Finalizar", icone::FINALIZAR))).clicked()
                {
                    acao = Some(Acao::Finalizar);
                }
                let gravar = egui::Button::new(format!("{} Gravar", icone::GRAVAR)).shortcut_text("Ctrl+S");
                if ui.add_enabled(e.sujo && invalido.is_none(), gravar).clicked() {
                    acao = Some(Acao::Gravar);
                }
            });
        });
        if let Some(erro) = &invalido {
            ui.colored_label(ui.visuals().error_fg_color, format!("Não dá para gravar: {}", atividade::explicar(erro, &e.doc)));
        }
        ui.separator();

        // Finalizado: o que já está gravado é histórico imutável.
        let fixo = (e.doc.registro.status == Status::Finalizado)
            .then(|| self.arquivos.iter().find(|a| a.doc.registro.id == e.id).map(|a| &a.doc))
            .flatten();
        atividade::painel(ui, e, &self.arquivos, fixo);
        // O painel é pintado antes desta coluna: nada daqui pode ser desenhado por cima dele.
        ui.shrink_clip_rect(ui.available_rect_before_wrap());

        ui.horizontal(|ui| {
            ui.selectable_value(&mut e.ver_grafo, false, "Registro");
            ui.selectable_value(&mut e.ver_grafo, true, "Grafo");
        });
        if e.ver_grafo {
            let aberta = atividade::aberta(e);
            if let Some(id) = grafo::mostrar(ui, &mut e.grafo, &mut e.doc, &mut e.sujo, aberta)
                && let Err(m) = atividade::abrir(e, id)
            {
                self.msg = m.into();
            }
            return acao;
        }

        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let r = ui.add(
                egui::TextEdit::singleline(&mut e.doc.registro.titulo)
                    .font(egui::TextStyle::Heading)
                    .hint_text("Título (obrigatório)")
                    .desired_width(f32::INFINITY),
            );
            e.sujo |= r.changed();
            let reg = &e.doc.registro;
            let finalizado = reg.finalizado_em.as_deref().map(|f| format!(" · Finalizado {}", data(f))).unwrap_or_default();
            ui.label(
                RichText::new(format!("Criado {} · Atualizado {}{finalizado} · {arquivo}", data(&reg.criado_em), data(&reg.atualizado_em)))
                    .weak()
                    .small(),
            );
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.selectable_value(&mut e.visualizar, false, format!("{} Editar", icone::EDITAR));
                ui.selectable_value(&mut e.visualizar, true, format!("{} Visualizar", icone::VISUALIZAR));
            });
            if e.visualizar {
                match e.doc.registro.descricao.as_deref() {
                    Some(t) => drop(CommonMarkViewer::new().show(ui, &mut self.md, t)),
                    None => drop(ui.label(RichText::new("(sem descrição)").weak().italics())),
                };
            } else {
                let mut texto = e.doc.registro.descricao.take().unwrap_or_default();
                let r = ui.add(
                    egui::TextEdit::multiline(&mut texto)
                        .code_editor()
                        .hint_text("Descrição em Markdown")
                        .desired_rows(16)
                        .desired_width(f32::INFINITY),
                );
                e.sujo |= r.changed();
                e.doc.registro.descricao = (!texto.is_empty()).then_some(texto);
            }
            ui.separator();
            atividade::lista(ui, e, fixo);
            ui.add_space(8.0);
            conteudo(ui, &e.doc);
            ui.add_space(24.0);
        });
        acao
    }
}

/// Menu Exportar do cabeçalho; exporta a cópia de trabalho. Devolve a mensagem para a barra de status.
fn exportar(ui: &mut egui::Ui, d: &Documento) -> Option<String> {
    let mut msg = None;
    ui.menu_button(format!("{} Exportar", icone::EXPORTAR), |ui| {
        if ui.button(format!("{} Copiar Mermaid", icone::COPIAR)).clicked() {
            ui.ctx().copy_text(export::mermaid(d));
            msg = Some("Mermaid copiado".into());
        }
        let slug = model::slug(&d.registro.titulo);
        if ui.button("Salvar relatório (.md)…").clicked() {
            msg = Some(salvar(&format!("{slug}-relatorio.md"), export::relatorio(d, &jiff::ZonedDateTime::now())));
        }
        if ui.button("Salvar Mermaid (.md)…").clicked() {
            msg = Some(salvar(&format!("{slug}-diagrama.md"), format!("```mermaid\n{}\n```\n", export::mermaid(d))));
        }
        if msg.is_some() {
            ui.close();
        }
    });
    msg
}

fn salvar(nome: &str, conteudo: String) -> String {
    let Some(p) = rfd::FileDialog::new().set_file_name(nome).add_filter("Markdown", &["md"]).save_file() else {
        return "Exportação cancelada".into();
    };
    match std::fs::write(&p, conteudo) {
        Ok(()) => format!("Exportado: {}", p.display()),
        Err(e) => format!("Erro ao exportar: {e}"),
    }
}

fn conteudo(ui: &mut egui::Ui, d: &Documento) {
    egui::CollapsingHeader::new(format!("Entidades ({})", d.entidades.len())).show(ui, |ui| {
        for e in &d.entidades {
            ui.label(format!("{} · {} · {}", e.nome, e.formato.as_deref().unwrap_or("—"), e.licenca.as_deref().unwrap_or("sem licença")));
        }
    });
    egui::CollapsingHeader::new(format!("Agentes ({})", d.agentes.len())).show(ui, |ui| {
        for g in &d.agentes {
            ui.label(format!("{} · {}{}", g.nome, g.tipo.rotulo(), g.afiliacao.as_deref().map(|s| format!(" · {s}")).unwrap_or_default()));
        }
    });
}
