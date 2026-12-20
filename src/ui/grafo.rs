//! Grafo nativo do Registro (Etapa 3, decisão #15, variante A): aba "Grafo" na tela do Registro.
//! Nós: Entidades (pílula; Revisão com borda tracejada) e Atividades (caixa com cor por tipo; o Agente é uma linha
//! da caixa, não um nó). Arestas: Entidade usada → Atividade → Entidade gerada; a da Revisão é tracejada.
//! Layout em camadas com `rust-sugiyama`, recalculado só quando o documento muda.
use super::icone;
use crate::model::{Direcao, Documento, TipoAtividade, TipoRelacaoOrigem};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2, epaint::CubicBezierShape};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use uuid::Uuid;

const LARGURA: f32 = 190.0;
const PAD: f32 = 8.0;
/// Espaço entre camadas, somado ao tamanho do nó no eixo da direção.
const VAO_CAMADA: f32 = 70.0;
const TIPOS: [TipoAtividade; 3] = [TipoAtividade::Criacao, TipoAtividade::Transformacao, TipoAtividade::Analise];

/// Vista do grafo do Registro aberto. Vive na `Edicao`: some ao sair do Registro.
pub(super) struct Estado {
    cena: Rect,
    /// Hash do documento (e da escala da tela) → layout.
    cache: Option<(u64, Layout)>,
    /// Nó sob o mouse no quadro anterior: realça as arestas dele.
    hover: Option<usize>,
    /// Próximo quadro mostra o grafo inteiro; senão, 1:1 a partir do primeiro nó.
    tudo: bool,
}

impl Default for Estado {
    fn default() -> Self {
        // `Rect::NOTHING` não é positivo: o primeiro quadro posiciona a vista.
        Self { cena: Rect::NOTHING, cache: None, hover: None, tudo: false }
    }
}

struct No {
    linhas: Vec<(String, bool)>,
    /// `Some` = nó de Atividade.
    atividade: Option<(Uuid, TipoAtividade)>,
    revisao: bool,
    dica: String,
}

struct Aresta {
    de: usize,
    para: usize,
    tracejada: bool,
}

struct Layout {
    centro: Vec<Pos2>,
    caixa: Rect,
}

fn cor(t: TipoAtividade) -> Color32 {
    match t {
        TipoAtividade::Criacao => Color32::from_rgb(60, 160, 90),
        TipoAtividade::Transformacao => Color32::from_rgb(60, 120, 210),
        TipoAtividade::Analise => Color32::from_rgb(150, 90, 200),
    }
}

fn dia(iso: &str) -> String {
    let d = super::data(iso);
    d.get(..10).map_or(d.clone(), str::to_owned)
}

fn cheio(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|s| !s.is_empty())
}

/// Índices: Entidades primeiro (na ordem do documento), depois Atividades.
fn montar(d: &Documento) -> (Vec<No>, Vec<Aresta>) {
    let agente = |id: Uuid| d.agentes.iter().find(|g| g.id == id).map_or("sem Agente", |g| g.nome.as_str());
    let mut nos: Vec<No> = d
        .entidades
        .iter()
        .map(|e| {
            let revisao = e.tipo_relacao_origem == Some(TipoRelacaoOrigem::Revisao);
            let mut linhas = vec![(e.nome.clone(), false)];
            linhas.extend(cheio(&e.formato).map(|f| (f.to_owned(), true)));
            if revisao {
                linhas.push(("revisão".into(), true));
            }
            let mut dica = e.nome.clone();
            for (k, v) in [("Formato", &e.formato), ("Licença", &e.licenca), ("Localização", &e.localizacao)] {
                if let Some(v) = cheio(v) {
                    dica.push_str(&format!("\n{k}: {v}"));
                }
            }
            if let Some(a) = d.atividades.iter().find(|a| a.id == e.gerada_por_atividade_id) {
                dica.push_str(&format!("\nGerada por: {} em {}", a.tipo.rotulo(), dia(&a.data_hora)));
            }
            dica.push_str(&crate::export::sufixo_relacao(d, e));
            No { linhas, atividade: None, revisao, dica }
        })
        .collect();
    let mut arestas = Vec::new();
    for (i, a) in d.atividades.iter().enumerate() {
        let k = d.entidades.len() + i;
        let mut linhas = vec![(format!("{} · {}", a.tipo.rotulo(), dia(&a.data_hora)), false), (agente(a.agente_id).to_owned(), true)];
        let mut dica = format!("{} · {} · {}", a.tipo.rotulo(), super::data(&a.data_hora), agente(a.agente_id));
        if let Some(s) = cheio(&a.descricao) {
            let curto: String = s.chars().take(60).collect();
            linhas.push((if curto.len() < s.len() { format!("{curto}…") } else { curto }, true));
            dica.push_str(&format!("\n{s}"));
        }
        dica.push_str("\n(clique para abrir o formulário)");
        nos.push(No { linhas, atividade: Some((a.id, a.tipo)), revisao: false, dica });
        for u in &a.entidades_usadas {
            if let Some(j) = d.entidades.iter().position(|e| e.id == *u) {
                arestas.push(Aresta { de: j, para: k, tracejada: false });
            }
        }
        for (j, g) in d.entidades.iter().enumerate().filter(|(_, g)| g.gerada_por_atividade_id == a.id) {
            arestas.push(Aresta { de: k, para: j, tracejada: g.tipo_relacao_origem == Some(TipoRelacaoOrigem::Revisao) });
        }
    }
    (nos, arestas)
}

/// Centros dos nós. Componentes desconexos ficam lado a lado, perpendiculares à direção.
fn calcular(tamanhos: &[Vec2], arestas: &[Aresta], dir: Direcao) -> Layout {
    let lr = dir == Direcao::LR;
    // O Sugiyama empilha camadas de cima para baixo: (largura na camada, altura da camada). LR troca os eixos.
    let vs: Vec<(u32, (f64, f64))> = tamanhos
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (w, h) = if lr { (s.y, s.x + VAO_CAMADA) } else { (s.x, s.y + VAO_CAMADA) };
            (i as u32, (f64::from(w), f64::from(h)))
        })
        .collect();
    let es: Vec<(u32, u32)> = arestas.iter().map(|a| (a.de as u32, a.para as u32)).collect();
    let cfg = rust_sugiyama::configure::Config { vertex_spacing: 28.0, ..Default::default() };
    let mut centro = vec![Pos2::ZERO; tamanhos.len()];
    let mut caixa = Rect::NOTHING;
    let mut cursor = 0.0f32;
    for (comp, _, _) in rust_sugiyama::from_vertices_and_edges(&vs, &es, &cfg) {
        let pos: Vec<(usize, Pos2)> = comp
            .into_iter()
            .filter(|(i, _)| *i < tamanhos.len())
            .map(|(i, (x, y))| (i, if lr { Pos2::new(y as f32, x as f32) } else { Pos2::new(x as f32, y as f32) }))
            .collect();
        let r = pos.iter().fold(Rect::NOTHING, |r, (i, p)| r.union(Rect::from_center_size(*p, tamanhos[*i])));
        let desloc = if lr { Vec2::new(-r.min.x, cursor - r.min.y) } else { Vec2::new(cursor - r.min.x, -r.min.y) };
        for (i, p) in pos {
            centro[i] = p + desloc;
            caixa = caixa.union(Rect::from_center_size(centro[i], tamanhos[i]));
        }
        cursor += if lr { r.height() } else { r.width() } + 60.0;
    }
    Layout { centro, caixa }
}

/// Vista 1:1 com o primeiro nó da primeira camada no começo da tela, centralizado na transversal. O canto da caixa
/// não serve: num grafo largo, os nós ficam longe dele e a tela abre vazia.
fn vista_inicial(lay: &Layout, tamanhos: &[Vec2], dir: Direcao, tela: Vec2) -> Rect {
    const MARGEM: f32 = 30.0;
    let inicio = |i: usize| {
        let r = Rect::from_center_size(lay.centro[i], tamanhos[i]);
        if dir == Direcao::LR { r.left() } else { r.top() }
    };
    let Some(raiz) = (0..tamanhos.len()).min_by(|&a, &b| inicio(a).total_cmp(&inicio(b))) else {
        return Rect::from_min_size(lay.caixa.min, tela);
    };
    let c = lay.centro[raiz];
    let min = if dir == Direcao::LR {
        Pos2::new(inicio(raiz) - MARGEM, c.y - tela.y / 2.0)
    } else {
        Pos2::new(c.x - tela.x / 2.0, inicio(raiz) - MARGEM)
    };
    Rect::from_min_size(min, tela)
}

/// Barra (direção, ajustar, legenda) e o grafo. `sujo` marca a troca de direção como edição não gravada.
/// `aberta` = Atividade no formulário (realçada). Devolve a Atividade clicada.
pub(super) fn mostrar(ui: &mut egui::Ui, st: &mut Estado, d: &mut Documento, sujo: &mut bool, aberta: Option<Uuid>) -> Option<Uuid> {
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
        ajustar |= ui.button(format!("{} Ajustar à tela", icone::AJUSTAR)).clicked();
        ui.separator();
        for t in TIPOS {
            // "■" não existe na fonte: quadrado pintado.
            ui.label(RichText::new("    ").background_color(cor(t)));
            ui.label(RichText::new(t.rotulo()).small());
        }
        ui.separator();
        ui.label(RichText::new("Ctrl+roda: zoom · arrastar: mover").weak().small());
    });
    if d.entidades.is_empty() && d.atividades.is_empty() {
        ui.label(RichText::new("Nada para mostrar: adicione uma Atividade.").weak().italics());
        return None;
    }

    let (nos, arestas) = montar(d);
    let texto = ui.visuals().text_color();
    let fraco = ui.visuals().weak_text_color();
    let galeras: Vec<Vec<Arc<egui::Galley>>> = nos
        .iter()
        .map(|n| {
            n.linhas
                .iter()
                .map(|(t, peq)| {
                    let (tam, c) = if *peq { (11.0, fraco) } else { (13.0, texto) };
                    ui.painter().layout(t.clone(), egui::FontId::proportional(tam), c, LARGURA - 2.0 * PAD)
                })
                .collect()
        })
        .collect();
    let tamanhos: Vec<Vec2> =
        galeras.iter().map(|g| Vec2::new(LARGURA, g.iter().map(|x| x.size().y + 2.0).sum::<f32>() + 2.0 * PAD)).collect();

    let mut h = DefaultHasher::new();
    (serde_json::to_string(d).unwrap_or_default(), ui.ctx().pixels_per_point().to_bits()).hash(&mut h);
    let chave = h.finish();
    if st.cache.as_ref().is_none_or(|(k, _)| *k != chave) {
        st.cache = Some((chave, calcular(&tamanhos, &arestas, d.registro.direcao_diagrama)));
    }
    let Some((_, lay)) = &st.cache else { return None };

    if ajustar {
        (st.cena, st.tudo) = (Rect::NOTHING, true);
    }
    if !st.cena.is_positive() {
        // 1:1 por padrão: encaixar tudo deixa o texto ilegível num Registro grande.
        st.cena = if std::mem::take(&mut st.tudo) {
            lay.caixa.expand(40.0)
        } else {
            vista_inicial(lay, &tamanhos, d.registro.direcao_diagrama, ui.available_size())
        };
    }

    // "Ajustar à tela" precisa caber mesmo num grafo com mais de 10 telas de largura.
    let caber = (ui.available_size() / lay.caixa.expand(40.0).size()).min_elem();
    let zoom = 0.1f32.min(caber)..=2.0;
    let lr = d.registro.direcao_diagrama == Direcao::LR;
    let realce = ui.visuals().selection.stroke.color;
    let ret = |i: usize| Rect::from_center_size(lay.centro[i], tamanhos[i]);
    let hover_antes = st.hover;
    let mut hover = None;
    let mut clicada = None;
    egui::Frame::canvas(ui.style()).inner_margin(0.0).show(ui, |ui| {
        egui::Scene::new().zoom_range(zoom).show(ui, &mut st.cena, |ui| {
            let p = ui.painter();
            // Arestas antes: ficam embaixo dos nós.
            for a in &arestas {
                let (ra, rb) = (ret(a.de), ret(a.para));
                let (eixo, lado, p0, p3) = if lr {
                    (Vec2::X, Vec2::Y, ra.right_center(), rb.left_center())
                } else {
                    (Vec2::Y, Vec2::X, ra.center_bottom(), rb.center_top())
                };
                let meio = (p3 - p0).dot(eixo).abs() * 0.5;
                let ativa = hover_antes.is_some_and(|h| h == a.de || h == a.para)
                    || aberta.is_some_and(|id| [a.de, a.para].iter().any(|&i| nos[i].atividade.is_some_and(|(x, _)| x == id)));
                let c = if ativa { realce } else { fraco };
                let traco = Stroke::new(if ativa { 2.2 } else { 1.2 }, c);
                let curva = CubicBezierShape::from_points_stroke([p0, p0 + eixo * meio, p3 - eixo * meio, p3], false, Color32::TRANSPARENT, traco);
                if a.tracejada {
                    let pts: Vec<Pos2> = (0..=24).map(|t| curva.sample(t as f32 / 24.0)).collect();
                    p.extend(egui::Shape::dashed_line(&pts, traco, 6.0, 4.0));
                } else {
                    p.add(curva);
                }
                p.add(egui::Shape::convex_polygon(vec![p3, p3 - eixo * 9.0 + lado * 4.5, p3 - eixo * 9.0 - lado * 4.5], c, Stroke::NONE));
            }
            for (i, n) in nos.iter().enumerate() {
                let r = ret(i);
                let resp = ui.interact(r, ui.scope_id().with(("no", i)), Sense::click());
                hover = hover.or(resp.hovered().then_some(i));
                let sel = n.atividade.is_some_and(|(id, _)| Some(id) == aberta);
                let borda = n.atividade.map_or(ui.visuals().widgets.noninteractive.fg_stroke.color, |(_, t)| cor(t));
                let fundo = n.atividade.map_or(ui.visuals().faint_bg_color, |(_, t)| cor(t).gamma_multiply(0.28));
                let traco = Stroke::new(if sel || resp.hovered() { 3.0 } else { 1.4 }, if sel { realce } else { borda });
                let raio = if n.atividade.is_some() { 6.0 } else { (r.height() / 2.0).min(22.0) };
                // Fundo opaco por baixo: o `fundo` é translúcido e as arestas passariam por trás.
                p.rect_filled(r, raio, ui.visuals().extreme_bg_color);
                if n.revisao {
                    p.rect_filled(r, raio, fundo);
                    let pts = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                    p.extend(egui::Shape::dashed_line(&pts, traco, 5.0, 3.0));
                } else {
                    p.rect(r, raio, fundo, traco, egui::StrokeKind::Inside);
                }
                let mut y = r.top() + PAD;
                for g in &galeras[i] {
                    p.galley(Pos2::new(r.center().x - g.size().x / 2.0, y), g.clone(), texto);
                    y += g.size().y + 2.0;
                }
                if let Some((id, _)) = n.atividade {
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
    if hover != hover_antes || clicada.is_some() {
        ui.ctx().request_repaint();
    }
    clicada
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model;

    fn exemplo() -> Documento {
        serde_json::from_value(model::exemplo()).unwrap()
    }

    #[test]
    fn nos_sao_entidades_e_atividades_com_arestas_de_uso_e_geracao() {
        let d = exemplo();
        let (nos, arestas) = montar(&d);
        assert_eq!(nos.len(), d.entidades.len() + d.atividades.len());
        let usos: usize = d.atividades.iter().map(|a| a.entidades_usadas.len()).sum();
        assert_eq!(arestas.len(), usos + d.entidades.len());
        // Uma Revisão no exemplo: só a aresta que a gera é tracejada.
        let revisoes = d.entidades.iter().filter(|e| e.tipo_relacao_origem == Some(TipoRelacaoOrigem::Revisao)).count();
        assert!(revisoes > 0);
        assert_eq!(arestas.iter().filter(|a| a.tracejada).count(), revisoes);
    }

    /// Regressão: num grafo largo, a vista abria no canto da caixa, longe de todos os nós (tela em branco).
    #[test]
    fn vista_inicial_mostra_um_no_inteiro_em_grafo_largo() {
        // Uma Entidade usada por 40 Atividades: a raiz fica no meio de uma camada bem mais larga que a tela.
        let tamanhos = vec![Vec2::new(LARGURA, 50.0); 41];
        let arestas: Vec<_> = (1..41).map(|para| Aresta { de: 0, para, tracejada: false }).collect();
        let tela = Vec2::new(1000.0, 600.0);
        for dir in [Direcao::LR, Direcao::TD] {
            let lay = calcular(&tamanhos, &arestas, dir);
            let raiz = Rect::from_center_size(lay.centro[0], tamanhos[0]);
            assert!(!Rect::from_min_size(lay.caixa.min, tela).intersects(raiz), "{dir:?}: o caso não reproduz o defeito");
            assert!(vista_inicial(&lay, &tamanhos, dir, tela).contains_rect(raiz), "{dir:?}");
        }
    }

    #[test]
    fn toda_aresta_aponta_no_sentido_da_direcao_sem_nos_sobrepostos() {
        let d = exemplo();
        let (nos, arestas) = montar(&d);
        let tamanhos = vec![Vec2::new(LARGURA, 50.0); nos.len()];
        for dir in [Direcao::LR, Direcao::TD] {
            let lay = calcular(&tamanhos, &arestas, dir);
            let eixo = |p: Pos2| if dir == Direcao::LR { p.x } else { p.y };
            for a in &arestas {
                assert!(eixo(lay.centro[a.de]) < eixo(lay.centro[a.para]), "{dir:?}: aresta {} → {} volta", a.de, a.para);
            }
            for i in 0..nos.len() {
                for j in i + 1..nos.len() {
                    let (ri, rj) = (Rect::from_center_size(lay.centro[i], tamanhos[i]), Rect::from_center_size(lay.centro[j], tamanhos[j]));
                    assert!(!ri.intersects(rj), "{dir:?}: nós {i} e {j} sobrepostos");
                }
            }
        }
    }
}
