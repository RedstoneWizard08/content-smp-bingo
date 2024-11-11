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
    data: string;
}

export interface ChangeUsername {
    type: "ChangeUsername";
    data: string;
}

export interface Toggle {
    type: "Toggle";
    data: number;
}

export interface GetCards {
    type: "GetCards";
}

export type Message = Handshake | Error | Board | AllData;
export type SentMessage = Login | ChangeUsername | Toggle | GetCards;
