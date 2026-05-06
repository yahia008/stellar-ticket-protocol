export const isConnected = jest.fn().mockResolvedValue(true);
export const isAllowed = jest.fn().mockResolvedValue(true);
export const setAllowed = jest.fn().mockResolvedValue(undefined);
export const getPublicKey = jest.fn().mockResolvedValue("GABC123TESTADDRESS");
export const requestAccess = jest.fn().mockResolvedValue("GABC123TESTADDRESS");
