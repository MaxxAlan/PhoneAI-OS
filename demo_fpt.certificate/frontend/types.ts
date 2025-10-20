
export interface Account {
  username: string;
  password: string;
  link: string | string[] | null;
}

export interface User {
  name: string;
  email: string;
  certificates: string[];
}
