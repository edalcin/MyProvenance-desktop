//! PROTÓTIPO DESCARTÁVEL (ticket #15 "Protótipo do grafo nativo na tela do Registro (Etapa 3)").
//! Três variantes de onde fica o grafo e de quais nós ele tem, trocadas pela barra flutuante (< >) ou ←/→:
//! A = aba "Grafo" na tela do Registro; nós = Entidades + Atividades (Agente como linha da Atividade).
//! B = grafo num painel acima do Registro (redimensionável); estilo do Mermaid exportado: só Entidades como nós,
//!     Atividades como rótulo de aresta (WYSIWYG com o export).
//! C = tela própria "Grafo" com Voltar; PROV completo: Entidade, Atividade e Agente como nós (wasAssociatedWith).
//! Em todas: zoom (Ctrl+roda) / pan (arrastar), LR/TD grava em `direcaoDiagrama`, clicar numa Atividade abre o
//! formulário no painel lateral, Exportar (copiar Mermaid, salvar relatório/Mermaid `.md`) no cabeçalho.
//! Variante inicial: env `VARIANTE=A|B|C`. Vive só na tag `prototipo-grafo`; nunca no `main`.
use crate::model::{Direcao, Documento, TipoAtividade, TipoRelacaoOrigem};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2, epaint::CubicBezierShape};
use std::hash::{DefaultHasher, Hash, Hasher};
use uuid::Uuid;

pub const VARIANTES: [&str; 3] = ["A · Aba Grafo (Entidade + Atividade)", "B · Painel acima (estilo Mermaid)", "C · Tela própria (PROV completo)"];
const LARGURA: f32 = 190.0;
const PAD: f32 = 8.0;

pub struct Estado {
    pub variante: usize,
    /// A: aba Grafo ativa. C: tela do Grafo aberta.
    pub grafo_aberto: bool,
    doc: Uuid,
    cena: Rect,
    cache: Option<(u64, Layout)>,
    hover: Option<usize>,
    /// Próximo quadro: mostrar o grafo inteiro (senão, 1:1 a partir do canto).
    tudo: bool,
}

impl Default for Estado {
    fn default() -> Self {
        let variante = match std::env::var("VARIANTE").as_deref() {
            Ok("B") => 1,
            Ok("C") => 2,
            _ => 0,
        };
        Self { variante, grafo_aberto: false, doc: Uuid::nil(), cena: Rect::NOTHING, cache: None, hover: None, tudo: false }
    }
}

impl Estado {
    pub fn registro(&mut self, id: Uuid) {
        if self.doc != id {
            *self = Self { variante: self.variante, doc: id, ..Self::default() };
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Forma {
    Caixa,
    Pilula,
    Casa,
}

struct No {
    linhas: Vec<(String, bool)>,
    forma: Forma,
    cor: Option<Color32>,
    atividade: Option<Uuid>,
    dica: String,
    tracejado: bool,
}

struct Aresta {
    de: usize,
    para: usize,
    rotulo: Option<String>,
    atividade: Option<Uuid>,
    tracejada: bool,
}

struct Layout {
    centro: Vec<Pos2>,
    caixa: Rect,
    ms: f64,
}

fn cor_tipo(t: TipoAtividade) -> Color32 {
    match t {
        TipoAtividade::Criacao => Color32::from_rgb(60, 160, 90),
        TipoAtividade::Transformacao => Color32::from_rgb(60, 120, 210),
        TipoAtividade::Analise => Color32::from_rgb(150, 90, 200),
    }
}

fn data_curta(iso: &str) -> String {
    super::data(iso).get(..10).unwrap_or(iso).to_owned()
}

fn agente(d: &Documento, id: Uuid) -> &str {
    d.agentes.iter().find(|g| g.id == id).map_or("sem Agente", |g| g.nome.as_str())
}

fn dica_entidade(d: &Documento, i: usize) -> String {
    let e = &d.entidades[i];
    let mut t = e.nome.clone();
    for (k, v) in [("Formato", &e.formato), ("Licença", &e.licenca), ("Localização", &e.localizacao)] {
        if let Some(v) = v.as_deref().filter(|s| !s.is_empty()) {
            t.push_str(&format!("\n{k}: {v}"));
        }
    }
    if let Some(a) = d.atividades.iter().find(|a| a.id == e.gerada_por_atividade_id) {
        t.push_str(&format!("\nGerada por: {} em {}", a.tipo.rotulo(), data_curta(&a.data_hora)));
    }
    t.push_str(&crate::export::sufixo_relacao(d, e));
    t
}

fn dica_atividade(d: &Documento, i: usize) -> String {
    let a = &d.atividades[i];
    let mut t = format!("{} · {} · {}", a.tipo.rotulo(), super::data(&a.data_hora), agente(d, a.agente_id));
    if let Some(s) = a.descricao.as_deref().filter(|s| !s.is_empty()) {
        t.push_str(&format!("\n{s}"));
    }
    t.push_str("\n(clique para abrir o formulário)");
    t
}

fn entidades(d: &Documento, cor: Option<Color32>, forma: Forma) -> Vec<No> {
    d.entidades
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let mut linhas = vec![(e.nome.clone(), false)];
            if let Some(f) = e.formato.as_deref().filter(|s| !s.is_empty()) {
                linhas.push((f.to_owned(), true));
            }
            if e.tipo_relacao_origem == Some(TipoRelacaoOrigem::Revisao) {
                linhas.push(("revisão".into(), true));
            }
            No {
                linhas,
                forma,
                cor,
                atividade: None,
                dica: dica_entidade(d, i),
                tracejado: e.tipo_relacao_origem == Some(TipoRelacaoOrigem::Revisao),
            }
        })
        .collect()
}

/// Nós e arestas de cada variante. Índices: Entidades primeiro, depois Atividades, depois Agentes.
fn montar(d: &Documento, variante: usize) -> (Vec<No>, Vec<Aresta>) {
    let ne = d.entidades.len();
    let idx_e = |id: Uuid| d.entidades.iter().position(|e| e.id == id);
    let mut arestas = Vec::new();
    if variante == 1 {
        // Igual a `export::mermaid`: Entidade usada → Entidade gerada, rótulo = Atividade.
        let nos = entidades(d, None, Forma::Caixa);
        for a in &d.atividades {
            if a.entidades_usadas.is_empty() {
                continue;
            }
            let rot = format!("{} ({}, {})", a.tipo.rotulo(), agente(d, a.agente_id), data_curta(&a.data_hora));
            for (j, g) in d.entidades.iter().enumerate().filter(|(_, g)| g.gerada_por_atividade_id == a.id) {
                for u in &a.entidades_usadas {
                    let Some(i) = idx_e(*u) else { continue };
                    let rev = g.tipo_relacao_origem == Some(TipoRelacaoOrigem::Revisao);
                    if rev && g.revisao_de_id != Some(*u) {
                        continue;
                    }
                    let sufixo = match g.tipo_relacao_origem {
                        Some(TipoRelacaoOrigem::Revisao) => " (revisão)",
                        Some(TipoRelacaoOrigem::Derivacao) => " (derivação)",
                        None => "",
                    };
                    arestas.push(Aresta { de: i, para: j, rotulo: Some(format!("{rot}{sufixo}")), atividade: Some(a.id), tracejada: rev });
                }
            }
        }
        return (nos, arestas);
    }
    let prov = variante == 2;
    let mut nos = if prov {
        entidades(d, Some(Color32::from_rgb(220, 180, 50)), Forma::Pilula)
    } else {
        entidades(d, None, Forma::Pilula)
    };
    for (i, a) in d.atividades.iter().enumerate() {
        let mut linhas = vec![(format!("{} · {}", a.tipo.rotulo(), data_curta(&a.data_hora)), false)];
        if !prov {
            linhas.push((agente(d, a.agente_id).to_owned(), true));
        }
        if let Some(s) = a.descricao.as_deref().filter(|s| !s.is_empty()) {
            let curto: String = s.chars().take(60).collect();
            linhas.push((if curto.len() < s.len() { format!("{curto}…") } else { curto }, true));
        }
        nos.push(No {
            linhas,
            forma: Forma::Caixa,
            cor: Some(if prov { Color32::from_rgb(80, 130, 220) } else { cor_tipo(a.tipo) }),
            atividade: Some(a.id),
            dica: dica_atividade(d, i),
            tracejado: false,
        });
        for u in &a.entidades_usadas {
            if let Some(j) = idx_e(*u) {
                arestas.push(Aresta { de: j, para: ne + i, rotulo: prov.then(|| "used".into()), atividade: None, tracejada: false });
            }
        }
        for (j, g) in d.entidades.iter().enumerate().filter(|(_, g)| g.gerada_por_atividade_id == a.id) {
            let rev = g.tipo_relacao_origem == Some(TipoRelacaoOrigem::Revisao);
            arestas.push(Aresta {
                de: ne + i,
                para: j,
                rotulo: prov.then(|| if rev { "wasRevisionOf" } else { "wasGeneratedBy" }.into()),
                atividade: None,
                tracejada: rev,
            });
        }
    }
    if prov {
        let base = nos.len();
        for (k, g) in d.agentes.iter().enumerate() {
            nos.push(No {
                linhas: vec![(g.nome.clone(), false), (g.tipo.rotulo().into(), true)],
                forma: Forma::Casa,
                cor: Some(Color32::from_rgb(230, 140, 50)),
                atividade: None,
                dica: format!("{} · {}{}", g.nome, g.tipo.rotulo(), g.afiliacao.as_deref().map(|s| format!(" · {s}")).unwrap_or_default()),
                tracejado: false,
            });
            for (i, _) in d.atividades.iter().enumerate().filter(|(_, a)| a.agente_id == g.id) {
                arestas.push(Aresta { de: base + k, para: ne + i, rotulo: Some("wasAssociatedWith".into()), atividade: None, tracejada: true });
            }
        }
    }
    (nos, arestas)
}

fn calcular(tamanhos: &[Vec2], arestas: &[Aresta], dir: Direcao, gap: f32) -> Layout {
    let t0 = std::time::Instant::now();
    let lr = dir == Direcao::LR;
    // Sugiyama: camadas de cima para baixo (size.0 = largura na camada, size.1 = altura da camada).
    let vs: Vec<(u32, (f64, f64))> = tamanhos
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (w, h) = if lr { (s.y, s.x + gap) } else { (s.x, s.y + gap) };
            (i as u32, (w as f64, h as f64))
        })
        .collect();
    let es: Vec<(u32, u32)> = arestas.iter().map(|a| (a.de as u32, a.para as u32)).collect();
    let cfg = rust_sugiyama::configure::Config { vertex_spacing: 28.0, ..Default::default() };
    let comps = rust_sugiyama::from_vertices_and_edges(&vs, &es, &cfg);
    let mut centro = vec![Pos2::ZERO; tamanhos.len()];
    let mut cursor = 0.0f32;
    let mut caixa = Rect::NOTHING;
    for (comp, _, _) in comps {
        let pos: Vec<(usize, Pos2)> = comp
            .into_iter()
            .filter(|(i, _)| *i < tamanhos.len())
            .map(|(i, (x, y))| (i, if lr { Pos2::new(y as f32, x as f32) } else { Pos2::new(x as f32, y as f32) }))
            .collect();
        let mut r = Rect::NOTHING;
        for (i, p) in &pos {
            r = r.union(Rect::from_center_size(*p, tamanhos[*i]));
        }
        // Componentes lado a lado no eixo da camada.
        let desloc = if lr { Vec2::new(-r.min.x, cursor - r.min.y) } else { Vec2::new(cursor - r.min.x, -r.min.y) };
        for (i, p) in pos {
            centro[i] = p + desloc;
            caixa = caixa.union(Rect::from_center_size(centro[i], tamanhos[i]));
        }
        cursor += if lr { r.height() } else { r.width() } + 60.0;
    }
    Layout { centro, caixa, ms: t0.elapsed().as_secs_f64() * 1000.0 }
}

/// Desenha o grafo do Registro. Devolve a Atividade clicada (nó ou rótulo de aresta).
pub fn grafo(ui: &mut egui::Ui, st: &mut Estado, d: &mut Documento, sujo: &mut bool, aberta: Option<Uuid>) -> Option<Uuid> {
    let (nos, arestas) = montar(d, st.variante);
    let texto = ui.visuals().text_color();
    let fraco = ui.visuals().weak_text_color();
    let galeras: Vec<Vec<std::sync::Arc<egui::Galley>>> = nos
        .iter()
        .map(|n| {
            n.linhas
                .iter()
                .map(|(t, peq)| {
                    let f = if *peq { egui::FontId::proportional(11.0) } else { egui::FontId::proportional(13.0) };
                    ui.painter().layout(t.clone(), f, if *peq { fraco } else { texto }, LARGURA - 2.0 * PAD)
                })
                .collect()
        })
        .collect();
    let tamanhos: Vec<Vec2> = galeras
        .iter()
        .map(|g| Vec2::new(LARGURA, g.iter().map(|x| x.size().y + 2.0).sum::<f32>() + 2.0 * PAD))
        .collect();

    let mut h = DefaultHasher::new();
    (st.variante, serde_json::to_string(d).unwrap_or_default(), ui.ctx().pixels_per_point().to_bits()).hash(&mut h);
    let chave = h.finish();
    if st.cache.as_ref().is_none_or(|(k, _)| *k != chave) {
        let gap = if st.variante == 1 { 150.0 } else { 70.0 };
        let lay = calcular(&tamanhos, &arestas, d.registro.direcao_diagrama, gap);
        st.cache = Some((chave, lay));
    }
    let lay = &st.cache.as_ref().unwrap().1;

    // Barra do grafo.
    let mut ajustar = false;
    ui.horizontal(|ui| {
        ui.label("Direção:");
        let antes = d.registro.direcao_diagrama;
        ui.selectable_value(&mut d.registro.direcao_diagrama, Direcao::LR, "Esquerda para direita");
        ui.selectable_value(&mut d.registro.direcao_diagrama, Direcao::TD, "Cima para baixo");
        if d.registro.direcao_diagrama != antes {
            *sujo = true;
            ajustar = true;
        }
        if ui.button("Ajustar à tela").clicked() {
            ajustar = true;
        }
        ui.label(
            RichText::new(format!("{} nós · {} arestas · layout {:.1} ms · Ctrl+roda = zoom, arrastar = mover", nos.len(), arestas.len(), lay.ms))
                .weak()
                .small(),
        );
        if st.variante != 1 {
            ui.separator();
            if st.variante == 0 {
                for t in [TipoAtividade::Criacao, TipoAtividade::Transformacao, TipoAtividade::Analise] {
                    ui.label(RichText::new("    ").background_color(cor_tipo(t)));
                    ui.label(RichText::new(t.rotulo()).small());
                }
            } else {
                for (c, t) in [((220, 180, 50), "Entidade"), ((80, 130, 220), "Atividade"), ((230, 140, 50), "Agente")] {
                    ui.label(RichText::new("    ").background_color(Color32::from_rgb(c.0, c.1, c.2)));
                    ui.label(RichText::new(t).small());
                }
            }
        }
    });
    if ajustar {
        (st.cena, st.tudo) = (Rect::NOTHING, true);
    }
    if !st.cena.is_positive() {
        st.cena = if std::mem::take(&mut st.tudo) {
            lay.caixa.expand(40.0)
        } else {
            Rect::from_min_size(lay.caixa.min - Vec2::splat(30.0), ui.available_size())
        };
    }

    let mut clicada = None;
    let hover_antes = st.hover;
    let mut hover = None;
    let frame = egui::Frame::canvas(ui.style()).inner_margin(0.0);
    frame.show(ui, |ui| {
        egui::Scene::new().zoom_range(0.1..=2.0).show(ui, &mut st.cena, |ui| {
            let p = ui.painter();
            let lr = d.registro.direcao_diagrama == Direcao::LR;
            let ret = |i: usize| Rect::from_center_size(lay.centro[i], tamanhos[i]);
            // Arestas primeiro (ficam embaixo dos nós).
            for (k, a) in arestas.iter().enumerate() {
                let (ra, rb) = (ret(a.de), ret(a.para));
                let (p0, p3, c1, c2) = if lr {
                    let (p0, p3) = (ra.right_center(), rb.left_center());
                    let dx = (p3.x - p0.x).abs() * 0.5;
                    (p0, p3, p0 + Vec2::X * dx, p3 - Vec2::X * dx)
                } else {
                    let (p0, p3) = (ra.center_bottom(), rb.center_top());
                    let dy = (p3.y - p0.y).abs() * 0.5;
                    (p0, p3, p0 + Vec2::Y * dy, p3 - Vec2::Y * dy)
                };
                let realce = hover_antes.is_some_and(|h| h == a.de || h == a.para) || (a.atividade.is_some() && a.atividade == aberta);
                let cor = if realce { ui.visuals().selection.stroke.color } else { fraco };
                let traco = Stroke::new(if realce { 2.2 } else { 1.2 }, cor);
                let curva = CubicBezierShape::from_points_stroke([p0, c1, c2, p3], false, Color32::TRANSPARENT, traco);
                if a.tracejada {
                    let pts: Vec<Pos2> = (0..=24).map(|t| curva.sample(t as f32 / 24.0)).collect();
                    p.extend(egui::Shape::dashed_line(&pts, traco, 6.0, 4.0));
                } else {
                    p.add(curva.clone());
                }
                let (dir, pe) = if lr { (Vec2::X, Vec2::Y) } else { (Vec2::Y, Vec2::X) };
                p.add(egui::Shape::convex_polygon(vec![p3, p3 - dir * 9.0 + pe * 4.5, p3 - dir * 9.0 - pe * 4.5], cor, Stroke::NONE));
                if let Some(rot) = &a.rotulo {
                    let peq = st.variante == 2;
                    let g = p.layout(rot.clone(), egui::FontId::proportional(if peq { 10.0 } else { 11.0 }), if peq { fraco } else { texto }, 150.0);
                    let r = Rect::from_center_size(curva.sample(0.5), g.size() + Vec2::splat(6.0));
                    if !peq {
                        p.rect(r, 4.0, ui.visuals().window_fill, Stroke::new(1.0, cor), egui::StrokeKind::Inside);
                    }
                    p.galley(r.min + Vec2::splat(3.0), g, texto);
                    if let Some(id) = a.atividade {
                        let resp = ui.interact(r, ui.scope_id().with(("rotulo", k)), Sense::click());
                        if resp.clicked() {
                            clicada = Some(id);
                        }
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                    }
                }
            }
            for (i, n) in nos.iter().enumerate() {
                let r = ret(i);
                let resp = ui.interact(r, ui.scope_id().with(("no", i)), Sense::click());
                if resp.hovered() {
                    hover = Some(i);
                }
                let sel = n.atividade.is_some() && n.atividade == aberta;
                let borda = n.cor.unwrap_or(ui.visuals().widgets.noninteractive.fg_stroke.color);
                let fill = match n.cor {
                    Some(c) => c.gamma_multiply(0.28),
                    None => ui.visuals().faint_bg_color,
                };
                let largura = if sel || resp.hovered() { 3.0 } else { 1.4 };
                let traco = Stroke::new(largura, if sel { ui.visuals().selection.stroke.color } else { borda });
                p.rect_filled(r, if n.forma == Forma::Pilula { r.height() / 2.0 } else { 6.0 }, ui.visuals().extreme_bg_color);
                match n.forma {
                    Forma::Casa => {
                        let pts = vec![
                            r.left_top() + Vec2::new(0.0, 10.0),
                            r.center_top(),
                            r.right_top() + Vec2::new(0.0, 10.0),
                            r.right_bottom(),
                            r.left_bottom(),
                        ];
                        p.add(egui::Shape::convex_polygon(pts, fill, traco));
                    }
                    f => {
                        let raio = if f == Forma::Pilula { (r.height() / 2.0).min(22.0) } else { 6.0 };
                        p.rect(r, raio, fill, if n.tracejado { Stroke::NONE } else { traco }, egui::StrokeKind::Inside);
                        if n.tracejado {
                            let pts = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                            p.extend(egui::Shape::dashed_line(&pts, traco, 5.0, 3.0));
                        }
                    }
                }
                let mut y = r.top() + PAD + if n.forma == Forma::Casa { 4.0 } else { 0.0 };
                for g in &galeras[i] {
                    let x = r.center().x - g.size().x / 2.0;
                    p.galley(Pos2::new(x, y), g.clone(), texto);
                    y += g.size().y + 2.0;
                }
                if let Some(id) = n.atividade {
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        clicada = Some(id);
                    }
                }
                resp.on_hover_text(&n.dica);
            }
        });
    });
    st.hover = hover;
    if hover != hover_antes {
        ui.ctx().request_repaint();
    }
    clicada
}

/// Menu Exportar do cabeçalho (todas as variantes). Devolve a mensagem para a barra de status.
pub fn exportar(ui: &mut egui::Ui, d: &Documento) -> Option<String> {
    let mut msg = None;
    ui.menu_button("Exportar", |ui| {
        if ui.button("Copiar Mermaid").clicked() {
            ui.ctx().copy_text(crate::export::mermaid(d));
            msg = Some("Mermaid copiado".into());
            ui.close();
        }
        let salvar = |nome: &str, conteudo: String| -> String {
            let Some(p) = rfd::FileDialog::new().set_file_name(nome).add_filter("Markdown", &["md"]).save_file() else {
                return "Exportação cancelada".into();
            };
            match std::fs::write(&p, conteudo) {
                Ok(()) => format!("Exportado: {}", p.display()),
                Err(e) => format!("Erro ao exportar: {e}"),
            }
        };
        let slug = crate::model::slug(&d.registro.titulo);
        if ui.button("Salvar relatório (.md)…").clicked() {
            msg = Some(salvar(&format!("{slug}-relatorio.md"), crate::export::relatorio(d, &jiff::Zoned::now())));
            ui.close();
        }
        if ui.button("Salvar Mermaid (.md)…").clicked() {
            msg = Some(salvar(&format!("{slug}-diagrama.md"), format!("```mermaid\n{}\n```\n", crate::export::mermaid(d))));
            ui.close();
        }
    });
    msg
}

/// Barra flutuante do protótipo: < variante > (←/→ quando nenhum campo tem foco).
pub fn barra(ctx: &egui::Context, st: &mut Estado) {
    let n = VARIANTES.len();
    let antes = st.variante;
    if ctx.memory(|m| m.focused().is_none()) {
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
            st.variante = (st.variante + n - 1) % n;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
            st.variante = (st.variante + 1) % n;
        }
    }
    egui::Area::new(egui::Id::unique("prototipo-barra"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -14.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(Color32::from_rgb(40, 40, 48)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let txt = |s: &str| RichText::new(s).color(Color32::WHITE).strong();
                    if ui.button("<").clicked() {
                        st.variante = (st.variante + n - 1) % n;
                    }
                    ui.label(txt(&format!("PROTÓTIPO  {}", VARIANTES[st.variante])));
                    if ui.button(">").clicked() {
                        st.variante = (st.variante + 1) % n;
                    }
                });
            });
        });
    if st.variante != antes {
        (st.cache, st.cena, st.grafo_aberto) = (None, Rect::NOTHING, st.variante == 1);
    }
}
