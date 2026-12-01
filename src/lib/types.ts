export interface CardData {
    id: number;
    name: string;
}

export interface BingoBoard {
    /**
     * This array's length should ALWAYS equal `states`'s length.
     */
    cards: CardData[];

    /**
     * This array's length should ALWAYS equal `cards`'s length.
     */
    states: boolean[];
}

export interface Handshake {
    type: "Handshake";
    data: string;
}

export interface Error {
    type: "Error";
    data: string;
}

export interface Board {
    type: "Board";
    data: BingoBoard;
}

export interface AllData {
    type: "AllData";
    data: Record<string, BingoBoard>;
}

export interface Login {
    type: "Login";
}

export interface Toggle {
    type: "Toggle";
    data: number;
}

export interface GetCards {
    type: "GetCards";
}

export interface LogInRequired {
    type: "LogInRequired";
}

export interface Reset {
    type: "Reset";
}

export type Message = Handshake | Error | Board | AllData | LogInRequired;
export type SentMessage = Login | Toggle | GetCards | Reset;
