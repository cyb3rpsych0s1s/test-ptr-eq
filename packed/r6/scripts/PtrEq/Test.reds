
import PtrEq.*

// CET console: Game.TestPtrEq();
public exec func TestPtrEq(_: GameInstance) {
  let one = CustomClass.Create(n"one");
  let onebis = one;
  let two = CustomClass.Create(n"two");
  let twobis = two;
  let three = CustomClass.Create(n"three");
  let references = [one, two, onebis, three, onebis, twobis];
  let dedup = CustomClass.Dedup(references);
  let size = ArraySize(dedup);
  let idx: Int32;
  let display = s"references (\(size)): [";
  for reference in dedup {
    if idx == 0 {
      display += s"{ name: \(NameToString(reference.Name())) }";
    } else {
      display += s", { name: \(NameToString(reference.Name())) }";
    }
    idx += 1;
  }
  display += s"]";
  FTLog(display);
}

