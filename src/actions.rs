pub struct Action {
    pub kind: ActionKind,
    pub intensity: f32,   // qué tan fuerte fue (impacto)
}

pub enum ActionKind {
    Attack(AttackType),
    Response(ResponseType),
    Error(ErrorType),
}

pub enum AttackType {
    Punchline,
    Metric,
    Rebuttal,     // ataque directo a algo dicho antes
    Personal,     // ataque al rival
    Abstract,     // ideas generales
}

pub enum ResponseType {
    DirectCounter,   // responde directamente
    Deflection,      // esquiva
    Flip,            // convierte ataque en ventaja
}

pub enum ErrorType {
    Incoherent,
    Stumble,         // trabarse
    WeakBar,         // barra sin impacto
}