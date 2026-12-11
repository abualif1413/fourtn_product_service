CREATE TABLE goods (
  id    uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  name  TEXT NOT NULL,
  brand TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE conversion (
  id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  goods_id   uuid NOT NULL REFERENCES goods (id) ON DELETE RESTRICT,
  unit       TEXT NOT NULL,
  conversion NUMERIC(10, 2) NOT NULL CHECK (conversion > 0),
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (goods_id, unit)
);

CREATE TABLE purchase_history (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  conversion_id uuid NOT NULL REFERENCES conversion (id) ON DELETE RESTRICT,
  qty           NUMERIC(12, 3) NOT NULL CHECK (qty > 0),
  price         NUMERIC(15, 2) NOT NULL CHECK (price >= 0),
  purchase_date DATE NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_conversion_goods_id ON conversion (goods_id);
CREATE INDEX idx_purchase_history_conversion_id ON purchase_history (conversion_id);
CREATE INDEX idx_purchase_history_purchase_date ON purchase_history (purchase_date);
