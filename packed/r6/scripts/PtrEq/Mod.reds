module PtrEq

public native class CustomClass {
  public final native func Name() -> CName;

  public native static func Create(name: CName) -> ref<CustomClass>;

  public native static func Dedup(references: array<ref<CustomClass>>) -> array<ref<CustomClass>>;
}

