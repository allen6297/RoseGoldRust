# Markdown program

RoseGold runs the fenced blocks below as one module. The prose is ignored.

```rg
import markdown_math;

fn show(): Void {
    print(markdown_math.add(2, 3));
}
```

The next block calls the function above.

```rosegold
fn main(): Int {
    show();
    return 0;
}
```

```python
print("ignored")
```
