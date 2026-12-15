use crate::{icons::icon, server::ui::workspace};
use std::collections::HashSet;

use axum::{Extension, Form, extract::Path, response::Response};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::PgPool;

use super::{Access, AuthError, SameOrigin, SessionUser, back, data, failure, redirect};
use crate::server::auth::page_error;
use crate::weighted_product::positive_finite;

#[derive(Default)]
pub(super) struct Scale {
    pub code: String,
    pub label: String,
    pub value: String,
}

#[derive(Default)]
pub(super) struct Item {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub weight: String,
    pub order: String,
    pub scales: Vec<Scale>,
}

#[derive(Deserialize)]
pub(super) struct Target {
    version: i64,
    item: Option<i64>,
}

struct Issue {
    field: String,
    error: AuthError,
}

fn invalid(field: impl Into<String>, message: &'static str) -> Issue {
    Issue {
        field: field.into(),
        error: AuthError::Invalid(message),
    }
}

fn positive(value: &str) -> bool {
    value.len() <= 350
        && value.bytes().all(|c| c.is_ascii_digit() || c == b'.')
        && value.parse::<f64>().is_ok_and(positive_finite)
}

fn valid_text(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.chars().count() <= max && !value.chars().any(char::is_control)
}

impl Item {
    fn parse(id: i64, fields: Vec<(String, String)>) -> Result<(Self, String), AuthError> {
        let mut item = Self {
            id,
            ..Default::default()
        };
        let mut action = String::new();
        let mut codes = Vec::new();
        let mut labels = Vec::new();
        let mut values = Vec::new();
        for (key, value) in fields {
            let v = value.trim();
            match key.as_str() {
                "kode" => item.code = v.to_ascii_uppercase(),
                "nama" => item.name = v.to_owned(),
                "jenis" => item.kind = v.to_owned(),
                "bobot" => item.weight = v.replace(',', "."),
                "urutan" => item.order = v.to_owned(),
                "kode_skala" => codes.push(v.to_owned()),
                "label" => labels.push(v.to_owned()),
                "nilai" => values.push(v.replace(',', ".")),
                "aksi" => action = v.to_owned(),
                _ => return Err(AuthError::Invalid("Kolom tidak dikenal.")),
            }
        }
        if codes.len() != labels.len() || codes.len() != values.len() {
            return Err(AuthError::Invalid(
                "Lengkapi kode, arti dan nilai setiap pilihan skala.",
            ));
        }
        item.scales = codes
            .into_iter()
            .zip(labels)
            .zip(values)
            .map(|((code, label), value)| Scale { code, label, value })
            .collect();
        Ok((item, action))
    }

    fn check(&self) -> Result<(), Issue> {
        if !valid_text(&self.code, 32) || self.code.chars().count() < 2 {
            return Err(invalid("kode", "Isi kode dengan 2–32 karakter."));
        }
        if !valid_text(&self.name, 100) {
            return Err(invalid("nama", "Isi nama kriteria dengan 1–100 karakter."));
        }
        if !matches!(self.kind.as_str(), "benefit" | "cost") {
            return Err(invalid("jenis", "Pilih benefit atau cost."));
        }
        if !positive(&self.weight) {
            return Err(invalid("bobot", "Masukkan bobot positif dan terhingga."));
        }
        if !self.order.parse::<i32>().is_ok_and(|n| n > 0) {
            return Err(invalid("urutan", "Gunakan bilangan bulat mulai dari 1."));
        }
        if self.scales.len() < 2 {
            return Err(invalid("skala", "Isi minimal dua pilihan skala."));
        }
        let mut codes = HashSet::new();
        for (i, s) in self.scales.iter().enumerate() {
            if !valid_text(&s.code, 32) || !codes.insert(s.code.trim()) {
                return Err(invalid(
                    format!("kode-{i}"),
                    "Isi kode skala yang unik dengan 1–32 karakter.",
                ));
            }
            if !valid_text(&s.label, 100) {
                return Err(invalid(
                    format!("label-{i}"),
                    "Jelaskan arti pilihan dengan 1–100 karakter.",
                ));
            }
            if !positive(&s.value) {
                return Err(invalid(
                    format!("nilai-{i}"),
                    "Masukkan nilai skala positif dan terhingga.",
                ));
            }
        }
        Ok(())
    }

    pub(super) fn problem(&self) -> Option<String> {
        self.check()
            .err()
            .map(|issue| format!("{} · {}", self.code, issue.error))
    }
}

pub(super) async fn editor(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(target): Path<Target>,
) -> Result<Response, AuthError> {
    let user = match user.and_then(|u| u.require(Access::ManageConfiguration).map(|()| u)) {
        Ok(u) => u,
        Err(e) => return Ok(page_error(e)),
    };
    let mut tx = pool.begin().await?;
    if let Err(err) = data::draft(&mut tx, target.version).await {
        return Ok(failure(err, None));
    }
    let items = data::items(&mut tx, target.version).await?;
    tx.commit().await?;
    let mut item = if let Some(id) = target.item {
        let Some(existing) = items.into_iter().find(|c| c.id == id) else {
            return Ok(failure(AuthError::NotFound, Some(target.version)));
        };
        existing
    } else {
        let last = items
            .last()
            .and_then(|c| c.order.parse::<i32>().ok())
            .unwrap_or(0);
        Item {
            order: last.saturating_add(1).to_string(),
            ..Default::default()
        }
    };
    item.scales
        .resize_with(item.scales.len().max(2), Scale::default);
    Ok(form(&user, target.version, item, None, None))
}

pub(super) async fn save(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(target): Path<Target>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let version = target.version;
    let mut tx = pool.begin().await?;
    if let Err(err) = data::draft(&mut tx, version).await {
        return Ok(failure(err, None));
    }
    if let Some(id) = target.item {
        let belongs: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM konfigurasi_kriteria WHERE id=$1 AND versi_id=$2)",
        )
        .bind(id)
        .bind(version)
        .fetch_one(&mut *tx)
        .await?;
        if !belongs {
            return Ok(failure(AuthError::NotFound, Some(version)));
        }
    }
    let (mut item, action) = Item::parse(target.item.unwrap_or(0), fields)?;
    if action == "tambah" {
        let index = item.scales.len();
        item.scales.push(Scale::default());
        return Ok(form(&user, version, item, None, Some(index)));
    }
    if let Some(i) = action
        .strip_prefix("hapus-")
        .and_then(|i| i.parse::<usize>().ok())
    {
        if i >= item.scales.len() || item.scales.len() <= 2 {
            return Err(AuthError::Invalid("Sisakan minimal dua pilihan skala."));
        }
        item.scales.remove(i);
        let index = i.min(item.scales.len() - 1);
        return Ok(form(&user, version, item, None, Some(index)));
    }
    if !matches!(action.as_str(), "" | "simpan") {
        return Err(AuthError::Invalid("Aksi tidak dikenal."));
    }
    if let Err(issue) = item.check() {
        return Ok(form(&user, version, item, Some(issue), None));
    }
    // Baris versi terkunci hingga penyimpanan selesai. Tunjukkan kolom yang perlu dikoreksi.
    let duplicate: Option<bool> = sqlx::query_scalar(
        "SELECT k.kode=$1 FROM konfigurasi_kriteria c JOIN kriteria k ON k.id=c.kriteria_id
         WHERE c.versi_id=$2 AND c.id<>$3 AND (k.kode=$1 OR c.urutan=$4::text::integer)
         ORDER BY (k.kode=$1) DESC LIMIT 1",
    )
    .bind(&item.code)
    .bind(version)
    .bind(item.id)
    .bind(&item.order)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(same_code) = duplicate {
        let (field, message) = if same_code {
            (
                "kode",
                "Kode sudah digunakan dalam versi ini. Pilih kode lain.",
            )
        } else {
            ("urutan", "Urutan sudah digunakan. Pilih nomor lain.")
        };
        let issue = Issue {
            field: field.into(),
            error: AuthError::Conflict(message),
        };
        return Ok(form(&user, version, item, Some(issue), None));
    }
    if let Err(err) = data::write_item(&mut tx, version, &item).await {
        return Ok(failure(err, Some(version)));
    }
    tx.commit().await?;
    Ok(redirect(version))
}

pub(super) async fn remove(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path((version, id)): Path<(i64, i64)>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let mut tx = pool.begin().await?;
    if let Err(err) = data::draft(&mut tx, version).await {
        return Ok(failure(err, None));
    }
    let result = sqlx::query("DELETE FROM konfigurasi_kriteria WHERE versi_id=$1 AND id=$2")
        .bind(version)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Ok(failure(AuthError::NotFound, Some(version)));
    }
    tx.commit().await?;
    Ok(redirect(version))
}

fn form(
    user: &SessionUser,
    version: i64,
    item: Item,
    issue: Option<Issue>,
    focus_row: Option<usize>,
) -> Response {
    let focus = focus_row.map(|i| format!("kode-{i}"));
    let title = if item.id == 0 {
        "Tambah kriteria"
    } else {
        "Ubah kriteria"
    };
    let status = issue
        .as_ref()
        .map_or(axum::http::StatusCode::OK, |i| i.error.status());
    let invalid = issue.as_ref().map_or("", |i| i.field.as_str());
    let feedback = |field: &str| {
        issue.as_ref().filter(|i|i.field==field).map(|i|view! {
        <small id="criteria-error" role="alert" class="access-error">{i.error.to_string()}</small>
    })
    };
    let input = |name: &'static str,
                 id: String,
                 label: &'static str,
                 value: String,
                 max: &'static str,
                 mode: &'static str| {
        let bad = invalid == id;
        let autofocus = bad || focus.as_ref() == Some(&id);
        let error = feedback(&id);
        view! {
            <div class="cr-field">
                <label for=id.clone()>{label}</label>
                <input id=id name=name value=value inputmode=mode required maxlength=max
                    autofocus=autofocus aria-invalid=bad.to_string() aria-describedby=bad.then_some("criteria-error")/>
                {error}
            </div>
        }
    };
    let removable = item.scales.len() > 2;
    let rows=item.scales.into_iter().enumerate().map(|(i,scale)|view!{
        <fieldset class="cr-row">
            <legend>{format!("Pilihan {}",i+1)}</legend>
            <div class="cr-fields">
                {input("kode_skala",format!("kode-{i}"),"Kode",scale.code,"32","text")}
                {input("nilai",format!("nilai-{i}"),"Nilai",scale.value,"350","decimal")}
                {input("label",format!("label-{i}"),"Arti pilihan",scale.label,"100","text")}
            </div>
            {removable.then(||view! {
                <button class="cr-link" name="aksi" value=format!("hapus-{i}") formnovalidate
                    aria-label=format!("Hapus pilihan {}",i+1)>{icon("trash-2")}"Hapus pilihan"</button>
            })}
        </fieldset>
    }).collect_view();
    let bad_kind = invalid == "jenis";
    workspace(
        user,
        "/kriteria",
        title,
        status,
        view! {
            {back(Some(version))}
            <h1>{title}</h1>
            <form class="access-form cr-editor" method="post">
                <input type="submit" hidden name="aksi" value="simpan"/>
                <div class="cr-pair">
                    {input("kode","kode".into(),"Kode kriteria",item.code,"32","text")}
                    {input("nama","nama".into(),"Nama kriteria",item.name,"100","text")}
                </div>
                <div class="cr-fields">
                    {input("urutan","urutan".into(),"Urutan",item.order,"10","numeric")}
                    <div class="cr-field">
                        <label for="jenis">"Jenis"</label>
                        <select id="jenis" name="jenis" required autofocus=bad_kind
                            aria-invalid=bad_kind.to_string() aria-describedby=bad_kind.then_some("criteria-error")>
                            <option value="">"Pilih jenis"</option>
                            <option value="benefit" selected={item.kind=="benefit"}>"Benefit"</option>
                            <option value="cost" selected={item.kind=="cost"}>"Cost"</option>
                        </select>
                        {feedback("jenis")}
                    </div>
                    {input("bobot","bobot".into(),"Bobot asli",item.weight,"350","decimal")}
                </div>
                <p>"Nilai yang lebih besar menaikkan prioritas pada benefit dan menurunkannya pada cost."</p>
                <h2>"Skala penilaian"</h2>
                <p>"Isi minimal dua pilihan dengan kode berbeda. Bobot dan nilai harus lebih dari nol. Desimal boleh memakai koma atau titik."</p>
                {feedback("skala")}
                {rows}
                <button name="aksi" value="tambah" class="access-secondary" formnovalidate>{icon("plus")}"Tambah pilihan"</button>
                <div class="cr-actions">
                    <button name="aksi" value="simpan">{icon("save")}"Simpan kriteria"</button>
                    <a href=format!("/kriteria/{version}")>"Batal"</a>
                </div>
            </form>
        },
    )
}

#[cfg(test)]
mod tests {
    use super::positive;
    #[test]
    fn accepts_positive_decimals_usable_by_wp() {
        for n in ["0.25", "1", "4.500"] {
            assert!(positive(n));
        }
        for n in ["", "0", "-1", "NaN", "Infinity", "1e999", "2.3.4"] {
            assert!(!positive(n));
        }
    }
}
