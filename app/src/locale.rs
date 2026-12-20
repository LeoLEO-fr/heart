//! Keep English keys stable for anatomy lookup and mesh export.
use crate::preferences;
pub use anatomy::vessel;
use std::sync::atomic::{AtomicU8, Ordering};

#[path = "greek.rs"]
mod greek;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Language {
    Russian,
    English,
    Greek,
}
use Language::*;
impl Language {
    pub const CHOICES: [(Self, &'static str); 3] = [
        (Russian, "Русский"),
        (English, "English"),
        (Greek, "Ελληνικά"),
    ];
    pub(crate) fn from_code(code: &str) -> Self {
        match code.trim() {
            "en" => English,
            "el" => Greek,
            _ => Russian,
        }
    }
    fn code(self) -> &'static str {
        match self {
            Russian => "ru",
            English => "en",
            Greek => "el",
        }
    }
}
static LANGUAGE: AtomicU8 = AtomicU8::new(Russian as u8);
/// Set the startup language (fed from [`crate::config::AppConfig`]).
/// Defaults to Russian until initialized.
pub fn init(lang: Language) {
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
}
pub fn current() -> Language {
    Language::CHOICES[LANGUAGE.load(Ordering::Relaxed) as usize].0
}
pub fn select(lang: Language) -> std::io::Result<()> {
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
    preferences::save("language", lang.code())
}
pub fn number(value: String) -> String {
    if current() == English {
        value
    } else {
        value.replace('.', ",")
    }
}
pub fn tr(key: &str) -> &str {
    match current() {
        English => key,
        Russian => russian(key),
        Greek => greek::translate(key),
    }
}

fn russian(key: &str) -> &str {
    match key {
        "Loading detailed anatomy…" => "Загрузка детальной модели…",
        "Model unavailable. Using Medium." => "Модель недоступна. Среднее качество.",
        "Retry" => "Повторить",
        "Settings" => "Настройки",
        "Language" => "Язык",
        "Theme" => "Тема",
        "Dark" => "Тёмная",
        "Light" => "Светлая",
        "Graphics quality" => "Качество графики",
        "Low" => "Низкий",
        "Medium" => "Средний",
        "High" => "Высокий",
        "Original heart and vessels" => "Исходные модели сердца и сосудов",
        "Reduced Grab3D heart and original vessels" => "Упрощённое сердце Grab3D и исходные сосуды",
        "Full Grab3D heart and detailed vessels" => "Сердце Grab3D и детализированные сосуды",
        "Setting applies to this session only" => "Настройка действует только в этом сеансе",
        "Right atrium" => "Правое предсердие",
        "Collects oxygen-poor blood from the body and completes ventricular filling with an atrial contraction." => {
            "Принимает бедную кислородом кровь из вен большого круга. При сокращении завершает наполнение правого желудочка."
        }
        "Venae cavae → tricuspid valve" => "Полые вены → трёхстворчатый клапан",
        "Right ventricle" => "Правый желудочек",
        "The thinner-walled anterior pump drives blood into the low-pressure pulmonary circulation." => {
            "Стенка правого желудочка тоньше, чем левого. Он направляет кровь в лёгкие под низким давлением."
        }
        "Tricuspid → pulmonary valve" => "Трёхстворчатый клапан → клапан лёгочного ствола",
        "Left atrium" => "Левое предсердие",
        "A posterior chamber that receives oxygenated blood from both lungs." => {
            "Расположено в задней части сердца. Принимает обогащённую кислородом кровь из обоих лёгких."
        }
        "Pulmonary veins → mitral valve" => "Лёгочные вены → митральный клапан",
        "Left ventricle" => "Левый желудочек",
        "The thick muscular wall generates pressure to send oxygen-rich blood throughout the body." => {
            "Толстая мышечная стенка создаёт давление, необходимое для доставки насыщенной кислородом крови ко всем органам."
        }
        "Mitral → aortic valve" => "Митральный клапан → аортальный клапан",
        "Tricuspid valve" => "Трёхстворчатый клапан",
        "Three leaflets close during ventricular systole to prevent backflow to the right atrium." => {
            "Во время систолы желудочков три створки смыкаются и препятствуют обратному току крови в правое предсердие."
        }
        "Right atrium → right ventricle" => "Правое предсердие → правый желудочек",
        "Mitral valve" => "Митральный клапан",
        "Two leaflets separate the left chambers and seal during ventricular contraction." => {
            "Две створки разделяют левые камеры сердца и смыкаются при сокращении желудочков."
        }
        "Left atrium → left ventricle" => "Левое предсердие → левый желудочек",
        "Pulmonary valve" => "Клапан лёгочного ствола",
        "Semilunar cusps allow ejection into the pulmonary trunk and close during relaxation." => {
            "Полулунные створки пропускают кровь в лёгочный ствол и закрываются при расслаблении желудочков."
        }
        "Right ventricle → pulmonary trunk" => "Правый желудочек → лёгочный ствол",
        "Aortic valve" => "Аортальный клапан",
        "Semilunar cusps open during ejection and prevent return of blood from the aorta." => {
            "Полулунные створки открываются при выбросе крови и препятствуют её возврату из аорты."
        }
        "Left ventricle → aorta" => "Левый желудочек → аорта",
        "Right lung" => "Правое лёгкое",
        "Three lobes surround a branching vascular bed where oxygen diffuses into blood and carbon dioxide leaves." => {
            "В трёх долях лёгкого разветвляется сеть сосудов. Здесь кислород поступает в кровь, а углекислый газ выходит из неё."
        }
        "Pulmonary artery → pulmonary veins" => "Лёгочная артерия → лёгочные вены",
        "Left lung" => "Левое лёгкое",
        "Two lobes with a cardiac notch accommodate the heart. Gas exchange occurs around alveoli." => {
            "Левое лёгкое состоит из двух долей. На его переднем крае есть вырезка для сердца. Газообмен происходит вокруг альвеол."
        }
        "Carries oxygen-poor blood from the right heart into progressively smaller branches around the alveoli." => {
            "Несёт бедную кислородом кровь из правого желудочка к мелким сосудам вокруг альвеол."
        }
        "Right ventricle → lung capillaries" => "Правый желудочек → капилляры лёгких",
        "Returns oxygenated blood from the gas exchange surface to the left side of the heart." => {
            "Возвращает насыщенную кислородом кровь из лёгких в левую половину сердца."
        }
        "Lung capillaries → left atrium" => "Капилляры лёгких → левое предсердие",
        "Oxygen diffuses into red cells across the thin alveolar barrier. The gradient here represents net uptake." => {
            "Кислород проходит через тонкую стенку альвеол и поступает в эритроциты. Изменение цвета отражает насыщение крови кислородом."
        }
        "Pulmonary arteriole → venule" => "Лёгочная артериола → венула",
        "Small, thin-walled vessels allow oxygen delivery to tissue. The colour gradient represents net extraction." => {
            "Через тонкие стенки капилляров кислород поступает в ткани. Цвет показывает, как кровь отдаёт кислород."
        }
        "Systemic arteriole → venule" => "Артериола большого круга → венула",
        "Branches from the high-pressure systemic tree. Pulsatile flow delivers oxygen to downstream tissues." => {
            "По артериям большого круга кровь под высоким давлением поступает к тканям. Скорость кровотока меняется с каждым сокращением сердца."
        }
        "Left ventricle → tissue capillaries" => "Левый желудочек → капилляры тканей",
        "Low-pressure return pathway. Tributaries converge to bring oxygen-poor blood back to the right heart." => {
            "Вены соединяются в более крупные сосуды и под низким давлением возвращают бедную кислородом кровь к сердцу."
        }
        "Tissue capillaries → right atrium" => "Капилляры тканей → правое предсердие",
        "The largest artery receives the left ventricle’s stroke volume. Its elastic wall stretches during ejection and recoils during relaxation." => {
            "Крупнейшая артерия принимает кровь из левого желудочка. Её упругая стенка растягивается при выбросе крови и возвращается к исходной форме в диастолу."
        }
        "Aortic valve → aortic arch" => "Аортальный клапан → дуга аорты",
        "The arch curves over the left main bronchus. Its branches supply the head, neck and arms." => {
            "Проходит над левым главным бронхом. Её ветви снабжают кровью голову, шею и руки."
        }
        "Ascending → descending aorta" => "Восходящая аорта → нисходящая аорта",
        "This wide vein drains the upper body, including the head and arms. It enters the right atrium from above." => {
            "Собирает кровь из верхней части тела, включая голову и руки. Впадает в правое предсердие сверху."
        }
        "Brachiocephalic veins → right atrium" => "Плечеголовные вены → правое предсердие",
        "The main return vessel below the diaphragm collects blood from the abdomen, pelvis and legs." => {
            "Собирает кровь из органов брюшной полости, таза и нижних конечностей и проводит её через диафрагму к сердцу."
        }
        "Iliac veins → right atrium" => "Подвздошные вены → правое предсердие",
        "This short vessel leaves the right ventricle and divides into the two pulmonary arteries. It carries oxygen-poor blood." => {
            "Выходит из правого желудочка и делится на две лёгочные артерии. Несёт бедную кислородом кровь."
        }
        "Pulmonary valve → lung arteries" => "Клапан лёгочного ствола → лёгочные артерии",
        "A paired artery in the neck. Its internal and external branches supply the brain and the face." => {
            "Парная артерия шеи. Её внутренняя и наружная ветви снабжают кровью головной мозг и ткани лица."
        }
        "Aortic branches → head and neck" => "Ветви аорты → голова и шея",
        "Arises near the aortic root and feeds the heart muscle itself. These branches lie along the outer surface." => {
            "Отходит от корня аорты и питает сердечную мышцу. Ветви проходят по поверхности сердца."
        }
        "Aortic root → myocardium" => "Корень аорты → миокард",
        "Collects blood from the heart muscle into a common venous channel on the posterior heart." => {
            "На задней поверхности сердца собирает венозную кровь из сердечной мышцы и направляет её в правое предсердие."
        }
        "Cardiac veins → right atrium" => "Вены сердца → правое предсердие",
        "A paired branch of the abdominal aorta that supplies a kidney for oxygen delivery and filtration." => {
            "Парная ветвь брюшной аорты. Доставляет кровь в почку для фильтрации и снабжения тканей кислородом."
        }
        "Abdominal aorta → kidney" => "Брюшная аорта → почка",
        "A major continuation of the external iliac artery into the thigh. Its branches supply muscles of the lower limb." => {
            "Продолжение наружной подвздошной артерии на бедре. Её ветви снабжают кровью мышцы нижней конечности."
        }
        "Iliac artery → lower limb" => "Подвздошная артерия → нижняя конечность",
        "Cranial artery" => "Артерия головы",
        "Cranial vein" => "Вена головы",
        "Digital artery" => "Пальцевая артерия",
        "Digital vein" => "Пальцевая вена",
        "Iliac artery" => "Подвздошная артерия",
        "Iliac vein" => "Подвздошная вена",
        "Tibial artery" => "Большеберцовая артерия",
        "Tibial vein" => "Большеберцовая вена",
        "Coronary branch" => "Коронарная ветвь",
        "Cardiac vein" => "Вена сердца",
        "Left ventricular outflow" => "Выход из левого желудочка",
        "Right ventricular outflow" => "Выход из правого желудочка",
        "Right ventricular inflow" => "Приток в правый желудочек",
        "Left ventricular inflow" => "Приток в левый желудочек",
        "Ventricular filling" => "Наполнение желудочков",
        "Atrial systole" => "Систола предсердий",
        "Isovolumetric contraction" => "Напряжение желудочков",
        "Ventricular ejection" => "Изгнание крови",
        "Isovolumetric relaxation" => "Расслабление желудочков",
        "Space" => "Пробел",
        "Resume" => "Пуск",
        "Pause" => "Пауза",
        "Reset simulation" => "Сбросить параметры",
        "Presentation mode  ·  F" => "Режим показа  ·  F",
        "Simulation" => "Симуляция",
        "Less  −" => "Скрыть  −",
        "More  +" => "Ещё  +",
        "Heart rate" => "ЧСС",
        "bpm" => "уд/мин",
        "Stroke volume" => "Ударный объём",
        "mL" => "мл",
        "Vessel diameter" => "Диаметр сосудов",
        "Simulation speed" => "Скорость симуляции",
        "Linked controls" => "Связанные параметры",
        "Output via stroke volume" => "Выброс через УО",
        "L/min" => "л/мин",
        "Velocity via diameter" => "Скорость по диаметру",
        "cm/s" => "см/с",
        "Reference systolic" => "Систолическое АД",
        "mmHg" => "мм рт. ст.",
        "Reference diastolic" => "Диастолическое АД",
        "Reference pressures apply at 72 bpm, 70 mL and 1× diameter." => {
            "Исходное давление задано для 72 уд/мин, 70 мл и диаметра 1×."
        }
        "Cardiac output" => "Минутный объём",
        "Blood pressure" => "Давление",
        "Aortic velocity" => "Скорость в аорте",
        "Cycle phase" => "Фаза цикла",
        "Anatomy" => "Анатомия",
        "Gas exchange" => "Газообмен",
        "Oxygen-rich" => "Много кислорода",
        "Oxygen-poor" => "Мало кислорода",
        "Focus" => "Приблизить",
        "Locate vessel" => "К сосуду",
        "Microscopy" => "Микроскопия",
        "Heart section" => "Разрез сердца",
        "Lung vessels" => "Сосуды лёгких",
        "Cells" => "Клетки",
        "Reference anatomy" => "Контуры органов",
        "ECG" => "ЭКГ",
        "PAUSED" => "ПАУЗА",
        "LIVE" => "ЗАПИСЬ",
        "P   Atrial depolarization\nQRS   Ventricular depolarization\nT   Ventricular repolarization\nThe trace uses a normalized amplitude." => {
            "P   Деполяризация предсердий\nQRS   Деполяризация желудочков\nT   Реполяризация желудочков\nАмплитуда сигнала нормирована."
        }
        "Non-diagnostic" => "Не для диагностики",
        "Educational ECG approximation  ·  Non-diagnostic" => "Учебная ЭКГ  ·  Не для диагностики",
        "Exit" => "Выход",
        "Exit   [F]" => "Выход   [F]",
        "Combined" => "Оба круга",
        "Systemic" => "Большой",
        "Pulmonary" => "Малый",
        "Isolate" => "Отдельно",
        "Stop following" => "Остановить",
        "Follow flow  →" => "Следить за током",
        "Longitudinal cutaway   /   Relative cell scale" => {
            "Продольный разрез  /  Условный масштаб клеток"
        }
        "Zoom in" => "Приблизить",
        "Zoom out" => "Отдалить",
        "Recenter" => "По центру",
        "Toggle labels" => "Показать или скрыть подписи",
        "Full body" => "Всё тело",
        "Thorax" => "Грудь",
        "Heart" => "Сердце",
        "Red blood cells    /    Vessel wall" => "Эритроциты    /    Стенка сосуда",
        "Drag to orbit   ·   Right-drag to pan   ·   Scroll to zoom" => {
            "ЛКМ — поворот  ·  ПКМ — сдвиг  ·  Колесо — масштаб"
        }
        "Pulse Atlas  ·  Cardiovascular Simulator" => "Pulse Atlas  ·  Симулятор кровообращения",
        "software compute" => "программный расчёт",
        "CPU" => "ЦП",
        "GPU" => "ГП",
        "mm" => "мм",
        "s" => "с",
        "Illustrated diameter" => "Диаметр в модели",
        "Flow" => "Поток",
        "aortic reference" => "от исходного в аорте",
        "tracers" => "расчёт частиц",
        "Right" => "Справа",
        "Left" => "Слева",
        "Superior lobe" => "Верхняя доля",
        "Middle lobe" => "Средняя доля",
        "Inferior lobe" => "Нижняя доля",
        "Superior segment" => "Верхний сегмент",
        "Anterosuperior segment" => "Передневерхний сегмент",
        "Anteroinferior segment" => "Передненижний сегмент",
        "Inferior segment" => "Нижний сегмент",
        "Posterior segment" => "Задний сегмент",
        "Fluid filters into the nephron while blood cells continue into the efferent arteriole." => {
            "Жидкость фильтруется в нефрон, а клетки крови поступают в выносящую артериолу."
        }
        "Afferent arteriole → efferent arteriole" => "Приносящая артериола → выносящая артериола",
        "Search anatomy" => "Поиск по анатомии",
        "Name or Latin term" => "Название или латинский термин",
        "No matches" => "Ничего не найдено",
        "Blood enters from" => "Кровь поступает из",
        "Blood flows to" => "Кровь направляется в",
        "Blood from the digestive organs and spleen crosses a second capillary bed in the liver." => {
            "Кровь от органов пищеварения и селезёнки проходит через вторую капиллярную сеть в печени."
        }
        "Digestive organs → liver sinusoids" => "Органы пищеварения → синусоиды печени",
        "These liver channels receive blood from the hepatic artery and portal vein. Both routes drain into hepatic veins." => {
            "В эти каналы поступает кровь из печёночной артерии и воротной вены. Оба пути ведут в печёночные вены."
        }
        "Liver → hepatic veins" => "Печень → печёночные вены",
        _ => vessel(key).map_or(key, |t| t.russian),
    }
}
#[cfg(test)]
#[test]
fn anatomy_translation_coverage() {
    for p in anatomy::Atlas::build().parts {
        for key in [p.name.as_str(), p.info, p.direction] {
            assert_ne!(
                greek::translate(key),
                key,
                "Missing Greek translation for {key}"
            );
            assert_ne!(russian(key), key, "Missing Russian translation for {key}");
        }
    }
}

#[test]
fn language_switch_changes_live_labels_and_persists() {
    select(English).unwrap();
    assert_eq!(tr("Graphics quality"), "Graphics quality");
    assert_eq!(number("1.25".into()), "1.25");
    assert_eq!(preferences::load("language"), "en");
    select(Greek).unwrap();
    assert_eq!(tr("Heart section"), "Τομή καρδιάς");
    assert_eq!(number("1.25".into()), "1,25");
    assert_eq!(Language::from_code(&preferences::load("language")), Greek);
    select(Russian).unwrap();
    assert_eq!(tr("Graphics quality"), "Качество графики");
    assert_eq!(number("1.25".into()), "1,25");
    assert_eq!(preferences::load("language"), "ru");
}

#[test]
fn vessel_glossary_covers_all_labels() {
    let a = anatomy::Atlas::build();
    for translate in [russian as fn(&str) -> &str, greek::translate] {
        let mut labels = std::collections::HashSet::new();
        for (i, p) in a.parts.iter().enumerate().filter(|(_, p)| p.vessel()) {
            assert!(
                vessel(&p.name).is_some_and(|t| !t.latin.is_empty()),
                "{}",
                p.name
            );
            let name = a.label(i, translate);
            assert!(labels.insert(name.clone()), "{name}");
        }
    }
}
