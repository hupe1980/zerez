```python
from zerez import ConnectionPoint

point = ConnectionPoint(
    synchronous=0,
    non_synchronous=300,
    storage=100,
    feed_in=300,
    voltage="medium",
)
proof = point.proof("non_synchronous")
print(proof.citation, proof.excess.feed_in)
# NELEV § 2(2), (2a) 30
```
