use std::any::TypeId;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::types::Spec;

thread_local! {
    static REGISTRY: RefCell<(HashMap<TypeId, String>, u64)> = RefCell::new((HashMap::new(), 0));
}

/// 함수 정체성 ID: `<type_name>_<N>`. 같은 함수 타입이면 같은 ID다
/// (Python `func_id`의 전역 레지스트리와 같다. Rust에서는 함수·클로저마다 타입이
/// 달라서 `TypeId`를 정체성으로 쓴다).
pub(crate) fn func_id<F: 'static>() -> String {
    REGISTRY.with(|r| {
        let mut r = r.borrow_mut();
        let key = TypeId::of::<F>();
        if let Some(id) = r.0.get(&key) {
            return id.clone();
        }
        r.1 += 1;
        let uid = format!("{}_{}", std::any::type_name::<F>(), r.1);
        r.0.insert(key, uid.clone());
        uid
    })
}

/// 규칙 ID: spec이 없으면 함수 ID, 있으면 `함수ID#spec1+spec2`(spec 정체성 문자열을 정렬).
pub(crate) fn rule_id(fid: &str, specs: &[Rc<dyn Spec>]) -> String {
    if specs.is_empty() {
        return fid.to_string();
    }
    let mut names: Vec<String> = specs.iter().map(|s| format!("{s:?}")).collect();
    names.sort();
    format!("{fid}#{}", names.join("+"))
}

/// 짧은 이름: `#` 앞 부분에서 마지막 `::`까지 떼어 낸다(Python은 `.`).
pub(crate) fn short_name(full: &str) -> String {
    let (base, spec) = match full.find('#') {
        Some(i) => full.split_at(i),
        None => (full, ""),
    };
    let base = match base.rfind("::") {
        Some(i) => &base[i + 2..],
        None => base,
    };
    format!("{base}{spec}")
}

#[cfg(test)]
mod tests {
    use super::short_name;

    #[test]
    fn short_name_strips_path() {
        assert_eq!(short_name("a::b::is_admin_1"), "is_admin_1");
        assert_eq!(short_name("is_admin_1"), "is_admin_1");
        assert_eq!(
            short_name("a::b::check_3#Role { name: \"x::y\" }"),
            "check_3#Role { name: \"x::y\" }"
        );
    }
}
