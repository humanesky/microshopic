import { useState } from "react";
import { readProduct } from "./product";
import styles from "./TryIt.module.css";

const START = `+++
name = "Blue mug"
price = "24.00"
+++

Hand-thrown stoneware, 350 ml.
Dishwasher safe.`;

/** A product file that can be edited, and the product it makes. */
export default function TryIt() {
  const [source, setSource] = useState(START);
  const [product, setProduct] = useState(() => readProduct(START).product);
  const { problem } = readProduct(source);

  function edit(text) {
    setSource(text);
    const { product: changed } = readProduct(text);
    // After a mistake, the product stays as it was, like in a live shop.
    if (changed) setProduct(changed);
  }

  return (
    <div className={styles.tryIt}>
      <div className={styles.file}>
        <label htmlFor="product-file">products/blue-mug/product.md</label>
        <textarea
          id="product-file"
          value={source}
          onChange={(event) => edit(event.target.value)}
          rows={8}
          spellCheck={false}
          autoComplete="off"
          autoCapitalize="off"
          aria-describedby="product-result"
          aria-invalid={Boolean(problem)}
        />
        <div id="product-result" className={styles.result} data-problem={Boolean(problem)} aria-live="polite">
          {problem ? (
            <>
              <strong>Line {problem.line}: {problem.message}</strong>
              <span>{problem.help}</span>
              <span>Until then, the shop stays as it was.</span>
            </>
          ) : (
            <span>Edit the file and the product changes. Try leaving out a quote mark.</span>
          )}
        </div>
      </div>
      <div className={styles.product}>
        <svg viewBox="0 0 320 240" aria-hidden="true">
          <ellipse cx="150" cy="203" rx="96" ry="13" fill="#d6d5f0" />
          <path d="M200 92h16a35 35 0 0 1 0 70h-16" fill="none" stroke="#3a35e6" strokeWidth="17" />
          <rect x="80" y="48" width="125" height="156" rx="13" fill="#3a35e6" />
        </svg>
        <h2>{product.name}</h2>
        <p className={styles.price}>{product.price} USD</p>
        <p>{product.description}</p>
      </div>
    </div>
  );
}
