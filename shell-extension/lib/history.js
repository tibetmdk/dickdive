const LIMIT = 30;

/** Earlier requests, reached with the arrow keys. Forgotten at logout. */
export class History {
    constructor() {
        this._requests = [];
        this._position = 0;
        this._draft = '';
    }

    add(request) {
        if (this._requests.at(-1) !== request)
            this._requests.push(request);
        this._requests = this._requests.slice(-LIMIT);
        this.rewind();
    }

    rewind() {
        this._position = this._requests.length;
        this._draft = '';
    }

    older(current) {
        if (this._position === this._requests.length)
            this._draft = current;
        this._position = Math.max(this._position - 1, 0);
        return this._requests[this._position] ?? current;
    }

    newer() {
        this._position = Math.min(this._position + 1, this._requests.length);
        return this._requests[this._position] ?? this._draft;
    }
}
