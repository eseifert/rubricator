// A sample that tries the corners of JSX.
import React, { useState } from 'react';

export default function App({ items = [], title }) {
  const [count, setCount] = useState(0);
  const style = { color: 'red', fontSize: 12 };
  return (
    <div className="app" style={style} data-count={count}>
      <h1>{title ?? "Untitled"} &amp; more</h1>
      <Foo.Bar prop="x" {...rest} />
      <input type="text" disabled value={`count: ${count}`} onChange={e => setCount(+e.target.value)} />
      {items.length > 0 && (
        <ul>
          {items.map((item, i) => <li key={i}>{item}</li>)}
        </ul>
      )}
      <>
        <!-- not a comment in JSX -->
        Fragment text, a < b
      </>
    </div>
  );
}
